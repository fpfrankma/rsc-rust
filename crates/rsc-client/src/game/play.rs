//! What happens fifty times a second.

use super::{CLICK_MARK, Game, HEIGHT, Message, Tab};
use rsc_proto::{chat, opcode::{ClientOp, ServerOp}, packet::Writer};

/// Ticks without anything to send before the client says that it is still there.
const PING_WAIT: i32 = 250;
const SEND_WAIT: i32 = 20;
/// Ticks without a packet after which the connection counts as lost.
const MAX_SILENCE: i32 = 1000;
const IDLE_LIMIT: i32 = 4500;
const FOUNTAIN: usize = 17;
const WINDMILL_SAILS: usize = 74;
/// Always looks like it is walking.
const RESTLESS_NPC: usize = 43;

fn towards(from: i32, to: i32, zoom: i32) -> i32 {
    if (from - to).abs() > 500 { to } else { from + (to - from) / (16 + (zoom - 500) / 15) }
}

impl Game {
    /// Moves everything on by a fiftieth of a second.
    pub fn tick(&mut self) {
        if let Some(reconnecting) = self.join.as_ref().map(|join| join.reconnecting) {
            if !self.advance_join() {
                return;
            }
            if reconnecting {
                self.play_on();
            } else if self.logged_in {
                self.play_tick();
            }
        } else {
            self.timer = self.timer.wrapping_add(1);
            self.ping_time += 1;
            if self.logged_in {
                self.play_tick();
            } else {
                self.input.idle = 0;
                self.login_tick();
            }
        }
        if self.join.is_some() {
            return;
        }
        self.input.pressed = 0;
        self.sway_camera();
        for time in &mut self.chat.flash {
            *time = (*time - 1).max(0);
        }
    }

    pub fn draw(&mut self) {
        if self.join.as_ref().is_some_and(|join| join.reconnecting) {
            self.draw_reconnecting();
        } else if self.logged_in {
            self.surface.logged_in = true;
            self.draw_game();
        } else {
            self.surface.logged_in = false;
            self.draw_login();
        }
    }

    /// The camera drifts a little, so that no two visits look the same.
    fn sway_camera(&mut self) {
        let camera = &mut self.camera;
        camera.sway_time += 1;
        if camera.sway_time > 500 {
            camera.sway_time = 0;
            let which = self.random.below(4);
            for i in 0..2 {
                if which & (1 << i) != 0 {
                    camera.sway[i] += camera.sway_step[i];
                }
            }
        }
        for i in 0..2 {
            if camera.sway[i] < -50 {
                camera.sway_step[i] = 2;
            } else if camera.sway[i] > 50 {
                camera.sway_step[i] = -2;
            }
        }
    }

    fn play_tick(&mut self) {
        self.input.idle += 1;
        if self.system_update > 1 {
            self.system_update -= 1;
        }
        self.check_connection();
        if self.join.is_none() {
            self.play_on();
        }
    }

    fn check_connection(&mut self) {
        let Some(connection) = &mut self.connection else { return self.lose_connection() };
        if connection.has_unsent() {
            self.ping_time = 0;
        }
        if self.ping_time > PING_WAIT {
            self.ping_time = 0;
            connection.write(ClientOp::Ping, &Writer::new());
        }
        if self.broken {
            return self.lose_connection();
        }
        self.unsent_time += 1;
        if self.unsent_time >= SEND_WAIT && connection.has_unsent() {
            self.unsent_time = 0;
            if connection.flush().is_err() {
                return self.lose_connection();
            }
        }
        // Something may have arrived just before the connection broke.
        let received = connection.receive();
        let packet = connection.decoder.next_packet();
        self.silence = if packet.is_some() { 0 } else { self.silence + 1 };
        let Some(packet) = packet else {
            self.broken = received.is_err() || self.silence > MAX_SILENCE;
            return;
        };
        let Some(op) = ServerOp::from_code(packet.opcode) else { return };
        if self.handle(op, &packet.body).is_err() {
            // The original also writes a report for the server, but closes the connection before sending it.
            self.connection = None;
            self.reset_login();
        }
    }

    pub(super) fn log_out(&mut self) {
        if !self.logged_in {
            return;
        }
        if self.combat_time > 450 {
            self.message("@cya@You can't logout during combat!", Message::Game);
        } else if self.combat_time > 0 {
            self.message("@cya@You can't logout for 10 seconds after combat", Message::Game);
        } else {
            self.send(ClientOp::Logout, &Writer::new());
            self.logout_time = 1000;
        }
    }

    /// The part of a tick after the connection was checked.
    fn play_on(&mut self) {
        self.logout_time = (self.logout_time - 1).max(0);
        if self.input.idle > IDLE_LIMIT && self.combat_time == 0 && self.logout_time == 0 {
            self.input.idle -= 500;
            self.log_out();
            return;
        }
        if let 8 | 9 = self.me().facing {
            self.combat_time = 500;
        }
        self.combat_time = (self.combat_time - 1).max(0);
        if self.choosing_looks {
            self.choose_looks();
            return;
        }
        self.move_characters();
        self.check_map();
        self.follow_player();
        if self.sleeping {
            self.sleep_tick();
            return;
        }
        self.use_chat();
        self.hold_mouse();
        if let 1 | 2 = self.input.pressed {
            self.click = self.input.pressed;
        }
        self.scene.set_mouse(self.input.x, self.input.y);
        self.input.pressed = 0;
        self.use_camera_keys();
        self.animate();
    }

    fn move_characters(&mut self) {
        for i in 0..self.players.here.len() {
            let index = self.players.here[i];
            if let Some(player) = self.players.get_mut(index) {
                player.advance();
                player.fade();
            }
            // Runs faster the more players are near.
            if self.death_time > 0 {
                self.death_time -= 1;
                if self.death_time == 0 {
                    self.message("You have been granted another life. Be more careful this time!", Message::Game);
                    self.message("You retain your skills. Your objects land where you died", Message::Game);
                }
            }
        }
        self.npcs.for_each(|npc| {
            if !npc.advance() && npc.npc == RESTLESS_NPC {
                npc.steps += 1;
            }
            npc.fade();
        });
        self.players.for_each(|player| player.projectile_time = (player.projectile_time - 1).max(0));
    }

    fn check_map(&mut self) {
        let check = &mut self.map_check;
        if self.tab != 2 {
            if check.steady > 0 {
                check.time += 1;
            }
            if check.wobbly > 0 {
                check.time = 0;
            }
            (check.steady, check.wobbly) = (0, 0);
        }
    }

    /// Lets the camera catch up with the player.
    fn follow_player(&mut self) {
        let (x, y) = (self.me().x, self.me().y);
        let camera = &mut self.camera;
        if (camera.x - x).abs() > 500 || (camera.y - y).abs() > 500 {
            (camera.x, camera.y) = (x, y);
        }
        (camera.x, camera.y) = (towards(camera.x, x, camera.zoom), towards(camera.y, y, camera.zoom));
        if self.options.auto_camera {
            let mut turn = camera.angle * 32 - camera.rotation;
            if turn == 0 {
                camera.turning = 0;
            } else {
                camera.turning += 1;
                // Takes the short way round.
                if turn > 128 {
                    turn -= 256;
                } else if turn < -128 {
                    turn += 256;
                }
                camera.rotation += (camera.turning * turn.abs() + 255) / 256 * turn.signum();
                camera.rotation &= 255;
            }
        }
        if self.map_check.time > 20 {
            (self.map_check.natural, self.map_check.time) = (false, 0);
        }
    }

    fn sleep_tick(&mut self) {
        if !self.input.line_done.is_empty() {
            let word = std::mem::take(&mut self.input.line_done);
            self.send_sleep_word(&word);
        }
        if self.input.pressed == 1 && self.over(57..456, 276..310) {
            self.send_sleep_word("-null-");
        }
        self.input.pressed = 0;
    }

    fn send_sleep_word(&mut self, word: &str) {
        let mut w = Writer::new();
        w.text(word);
        if !self.map_check.natural {
            w.u8(0);
            self.map_check.natural = true;
        }
        self.send(ClientOp::SleepWord, &w);
        self.input.clear_line();
        self.sleep_status = Some("Please wait...");
    }

    fn use_chat(&mut self) {
        if self.input.y > HEIGHT - 4 {
            if self.input.pressed == 1 {
                let chat = &mut self.chat;
                match self.input.x {
                    16..96 => chat.tab = Tab::All,
                    111..194 => {
                        chat.tab = Tab::Chat;
                        chat.panel.scroll_to_end(chat.history);
                    }
                    216..295 => {
                        chat.tab = Tab::Quest;
                        chat.panel.scroll_to_end(chat.quest);
                    }
                    316..395 => {
                        chat.tab = Tab::Private;
                        chat.panel.scroll_to_end(chat.private);
                    }
                    418..497 => {
                        (self.report.step, self.report.offence) = (1, 0);
                        self.input.clear_line();
                    }
                    _ => {}
                }
            }
            (self.input.pressed, self.input.held) = (0, 0);
        }
        self.chat.panel.mouse(self.input.x, self.input.y, self.input.pressed, self.input.held);
        // The scroll bar takes clicks that would otherwise walk.
        if self.chat.tab != Tab::All && self.input.x >= 494 && self.input.y >= HEIGHT - 66 {
            self.input.pressed = 0;
        }
        if self.chat.panel.take_click(self.chat.input) {
            let text = self.chat.panel.text(self.chat.input).to_owned();
            self.chat.panel.set_text(self.chat.input, "");
            self.say(&text);
        }
        if self.chat.tab == Tab::All {
            for (_, time) in &mut self.chat.recent {
                *time = (*time - 1).max(0);
            }
        }
        if self.death_time != 0 {
            self.input.pressed = 0;
        }
    }

    fn say(&mut self, text: &str) {
        let mut w = Writer::new();
        if let Some(command) = text.strip_prefix("::") {
            w.text(command);
            self.send(ClientOp::Command, &w);
            return;
        }
        let packed = chat::encode(text);
        w.bytes(&packed);
        self.send(ClientOp::Chat, &w);
        let text = self.filter.filter(&chat::decode(&packed));
        let line = format!("{}: {text}", self.me().name);
        self.me_mut().say(text);
        self.message(&line, Message::Chat);
    }

    /// Offers more at a time the longer the button is held.
    fn hold_mouse(&mut self) {
        if !self.trade.open && !self.duel.open {
            (self.hold_time, self.repeat) = (0, 0);
            return;
        }
        self.hold_time = if self.input.held != 0 { self.hold_time + 1 } else { 0 };
        self.repeat += match self.hold_time {
            601.. => 5000,
            451.. => 500,
            301.. => 50,
            151.. => 5,
            51.. => 1,
            21.. if self.hold_time & 5 == 0 => 1,
            _ => 0,
        };
    }

    fn use_camera_keys(&mut self) {
        if self.options.auto_camera {
            if self.camera.turning != 0 {
                return self.zoom_camera();
            }
            for (key, step) in [(self.input.left, 1), (self.input.right, 7)] {
                if !key {
                    continue;
                }
                self.camera.angle = (self.camera.angle + step) & 7;
                if !self.indoors {
                    if self.camera.angle & 1 == 0 {
                        self.camera.angle = (self.camera.angle + step) & 7;
                    }
                    for _ in 0..8 {
                        if self.camera_fits(self.camera.angle) {
                            break;
                        }
                        self.camera.angle = (self.camera.angle + step) & 7;
                    }
                }
            }
            (self.input.left, self.input.right) = (false, false);
        } else if self.input.left {
            self.camera.rotation = (self.camera.rotation + 2) & 255;
        } else if self.input.right {
            self.camera.rotation = (self.camera.rotation - 2) & 255;
        }
        self.zoom_camera();
    }

    fn zoom_camera(&mut self) {
        if self.indoors && self.camera.zoom > 550 {
            self.camera.zoom -= 4;
        } else if !self.indoors && self.camera.zoom < 750 {
            self.camera.zoom += 4;
        }
    }

    /// Turns the automatic camera to where nothing is in the way, diagonally if possible.
    pub(super) fn turn_camera(&mut self) {
        let angle = self.camera.angle;
        let fits = |by: i32| Some((angle + by) & 7).filter(|&angle| self.camera_fits(angle));
        if angle & 1 == 1 && fits(0).is_some() {
            return;
        }
        let near = [0, 1, -1, 2, -2, 3, -3, 4].into_iter().find_map(fits).unwrap_or(angle);
        let beside = |by: i32| Some((near + by) & 7).filter(|&angle| self.camera_fits(angle));
        self.camera.angle = if near & 1 == 0 && self.camera_fits(near) {
            beside(1).or_else(|| beside(-1)).unwrap_or(near)
        } else {
            near
        };
    }

    fn animate(&mut self) {
        self.click_mark.time -= self.click_mark.time.signum();
        debug_assert!(self.click_mark.time.abs() <= CLICK_MARK);
        self.scene.textures[FOUNTAIN].scroll();
        self.frame_time += 1;
        if self.frame_time > 5 {
            self.frame_time = 0;
            let frames = &mut self.frames;
            frames.fire = (frames.fire + 1) % 3;
            frames.torch = (frames.torch + 1) % 4;
            frames.claw = (frames.claw + 1) % 5;
        }
        for object in &self.objects {
            if object.id == WINDMILL_SAILS && (0..96).contains(&object.x) && (0..96).contains(&object.y) {
                self.scene.models[object.model].rotate(1, 0, 0);
            }
        }
        // As in the original, the one after a bubble that ends misses a tick.
        let mut at = 0;
        while let Some(bubble) = self.bubbles.get_mut(at) {
            bubble.time += 1;
            if bubble.time > 50 {
                self.bubbles.remove(at);
            }
            at += 1;
        }
    }
}
