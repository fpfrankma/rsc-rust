//! The login screens, and logging in and out.

use super::{Game, Key, LOGO, MEDIA, WIDTH};
use crate::{net::Connection, panel::Panel};
use rsc_proto::{login::{self, Answer, session_request}, name::login_field, opcode::ClientOp, packet::Writer};
use std::io::{self, ErrorKind};

const PLEASE: &str = "Please enter your username and password";
const RETRIES: i32 = 10;
/// Ticks of a fiftieth of a second.
const RETRY_WAIT: i32 = 250;
const FULL_WAIT: i32 = 100;
const ANSWER_WAIT: i32 = 1500;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Screen {
    Welcome,
    NewUser,
    ExistingUser,
}

/// The login screens and what was typed into them.
pub struct Login {
    screen: Screen,
    /// Ticks until a full world may be tried again.
    full_time: i32,
    pub user: String,
    pub password: String,
    welcome: Panel,
    new_user: Option<usize>,
    existing_user: usize,
    new_panel: Panel,
    new_ok: usize,
    panel: Panel,
    status: usize,
    user_input: usize,
    password_input: usize,
    ok: usize,
    cancel: usize,
}

impl Login {
    pub fn new(members: bool) -> Self {
        const X: i32 = WIDTH / 2;
        let button = |panel: &mut Panel, [x, y, width, height]: [i32; 4], text: &str, font: usize| {
            panel.add_background(x, y, width, height);
            panel.add_text(x, y, text, font, false);
            panel.add_button(x, y, width, height)
        };
        let mut welcome = Panel::new();
        let (new_user, existing_user) = if members {
            welcome.add_text(X, 240, "Welcome to RuneScape", 4, true);
            welcome.add_text(X, 255, "You need a member account to use this server", 4, true);
            (None, button(&mut welcome, [X, 290, 200, 35], "Click here to login", 5))
        } else {
            welcome.add_text(X, 240, "Click on an option", 5, true);
            let new_user = button(&mut welcome, [X - 100, 280, 120, 35], "New User", 5);
            (Some(new_user), button(&mut welcome, [X + 100, 280, 120, 35], "Existing User", 5))
        };

        let mut new_panel = Panel::new();
        new_panel.add_text(X, 238, "To create an account please go back to the", 4, true);
        new_panel.add_text(X, 258, "www.runescape.com front page, and choose 'create account'", 4, true);
        let new_ok = button(&mut new_panel, [X, 297, 150, 34], "Ok", 5);

        let mut panel = Panel::new();
        let status = panel.add_text(X, 220, PLEASE, 4, true);
        panel.add_background(X - 116, 258, 200, 40);
        panel.add_text(X - 116, 248, "Username:", 4, false);
        let user_input = panel.add_input([X - 116, 268, 200, 40], 4, 12, false);
        panel.add_background(X - 66, 305, 200, 40);
        panel.add_text(X - 66, 295, "Password:", 4, false);
        let password_input = panel.add_input([X - 66, 315, 200, 40], 4, 20, true);
        let ok = button(&mut panel, [X + 154, 250, 120, 25], "Ok", 4);
        let cancel = button(&mut panel, [X + 154, 280, 120, 25], "Cancel", 4);
        panel.focus(user_input);

        Self {
            screen: Screen::Welcome, full_time: 0, user: String::new(), password: String::new(), welcome, new_user,
            existing_user, new_panel, new_ok, panel, status, user_input, password_input, ok, cancel,
        }
    }

    fn open_panel(&mut self) -> &mut Panel {
        match self.screen {
            Screen::Welcome => &mut self.welcome,
            Screen::NewUser => &mut self.new_panel,
            Screen::ExistingUser => &mut self.panel,
        }
    }

    pub fn key(&mut self, key: Key) {
        self.open_panel().key(key);
    }

}

enum Stage {
    /// Waits before trying, or before saying that the world is full.
    Wait { ticks: i32, full: bool },
    Session,
    Answer,
}

/// A login on its way. The game stands still until it is done.
pub struct Join {
    pub reconnecting: bool,
    stage: Stage,
    waited: i32,
}

impl Game {
    fn show_status(&mut self, [first, second]: [&str; 2]) {
        self.login.panel.set_text(self.login.status, format!("{first} {second}"));
        // Clicks on the fields only count once they are drawn, and the original draws here.
        self.draw_login();
    }

    pub(super) fn login_tick(&mut self) {
        let (x, y, pressed, held) = (self.input.x, self.input.y, self.input.pressed, self.input.held);
        let login = &mut self.login;
        login.full_time = (login.full_time - 1).max(0);
        login.open_panel().mouse(x, y, pressed, held);
        match login.screen {
            Screen::Welcome => {
                if login.new_user.is_some_and(|button| login.welcome.take_click(button)) {
                    login.screen = Screen::NewUser;
                }
                if login.welcome.take_click(login.existing_user) {
                    login.screen = Screen::ExistingUser;
                    login.panel.set_text(login.status, PLEASE);
                    login.panel.set_text(login.user_input, "");
                    login.panel.set_text(login.password_input, "");
                    login.panel.focus(login.user_input);
                }
            }
            Screen::NewUser => {
                if login.new_panel.take_click(login.new_ok) {
                    login.screen = Screen::Welcome;
                }
            }
            Screen::ExistingUser => {
                if login.panel.take_click(login.cancel) {
                    login.screen = Screen::Welcome;
                }
                if login.panel.take_click(login.user_input) {
                    login.panel.focus(login.password_input);
                }
                if login.panel.take_click(login.password_input) || login.panel.take_click(login.ok) {
                    login.user = login.panel.text(login.user_input).to_owned();
                    login.password = login.panel.text(login.password_input).to_owned();
                    self.start_join(false);
                }
            }
        }
    }

    fn start_join(&mut self, reconnecting: bool) {
        let full = self.login.full_time > 0;
        if !full && login_field(&self.login.user, 20).trim().is_empty() {
            self.show_status(["You must enter both a username", "and a password - Please try again"]);
            return;
        }
        if !reconnecting || full {
            self.show_status(["Please wait...", "Connecting to server"]);
        }
        let ticks = if full { FULL_WAIT } else { 0 };
        self.join = Some(Join { reconnecting, stage: Stage::Wait { ticks, full }, waited: 0 });
    }

    /// Goes on with a login. Returns whether it is over, for better or worse.
    pub(super) fn advance_join(&mut self) -> bool {
        let Some(mut join) = self.join.take() else { return true };
        join.waited += 1;
        match self.try_join(&mut join) {
            Ok(true) => return true,
            Ok(false) => {}
            Err(_) if self.retries > 0 => {
                self.retries -= 1;
                join.stage = Stage::Wait { ticks: RETRY_WAIT, full: false };
                join.waited = 0;
            }
            Err(_) => {
                self.connection = None;
                if join.reconnecting {
                    self.forget_login();
                } else {
                    self.show_status(["Sorry! Unable to connect.", "Check internet settings or try another world"]);
                }
                return true;
            }
        }
        self.join = Some(join);
        false
    }

    fn try_join(&mut self, join: &mut Join) -> io::Result<bool> {
        match join.stage {
            Stage::Wait { ticks, .. } if join.waited <= ticks => return Ok(false),
            Stage::Wait { full: true, .. } => {
                self.show_status(["Sorry! The server is currently full.", "Please try again later"]);
                return Ok(true);
            }
            Stage::Wait { .. } => {
                let mut connection = Connection::new((self.connect)()?);
                let user = login_field(&self.login.user, 20);
                connection.write(ClientOp::Session, &Writer(session_request(&user)));
                connection.flush()?;
                self.connection = Some(connection);
                (join.stage, join.waited) = (Stage::Session, 0);
                return Ok(false);
            }
            Stage::Session | Stage::Answer => {}
        }
        if join.waited > ANSWER_WAIT {
            return Err(ErrorKind::TimedOut.into());
        }
        let connection = self.connection.as_mut().ok_or(ErrorKind::NotConnected)?;
        // The server may close right after its answer, so look at what came first.
        let received = connection.receive();
        if let Stage::Session = join.stage {
            let Some(session) = connection.decoder.raw().map(i64::from_be_bytes) else {
                return received.map(|()| false);
            };
            if session == 0 {
                self.show_status(["Login server offline.", "Please try again in a few mins"]);
                return Ok(true);
            }
            let random = [0; 2].map(|_| self.random.below(99_999_999));
            let login = login::Login::new(&self.login.user, &self.login.password, join.reconnecting, session, random);
            let body = login.encode(&self.key).ok_or(ErrorKind::InvalidInput)?;
            connection.write(ClientOp::Login, &Writer(body));
            connection.flush()?;
            connection.start_ciphers(login.keys);
            (join.stage, join.waited) = (Stage::Answer, 0);
            return Ok(false);
        }
        let Some([code]) = connection.decoder.raw() else { return received.map(|()| false) };
        (self.unsent_time, self.silence, self.broken) = (0, 0, false);
        match Answer::from_code(code) {
            Answer::Welcome { moderator } => {
                (self.moderator, self.retries) = (moderator, 0);
                self.reset_game();
            }
            Answer::Reconnected => self.retries = 0,
            Answer::Refused { .. } if join.reconnecting => self.reset_login(),
            Answer::Refused { lines, full } => {
                self.show_status(lines);
                if full {
                    self.login.full_time = 1500;
                }
            }
        }
        Ok(true)
    }

    fn reset_game(&mut self) {
        (self.system_update, self.combat_style, self.logout_time) = (0, 0, 0);
        (self.login.screen, self.logged_in) = (Screen::Welcome, true);
        self.input.clear_message();
        self.surface.black_screen();
        self.drop_objects(|_| true);
        self.drop_walls(|_| true);
        self.ground_items.clear();
        // The camera stays with the old player until the server says where the new one is.
        self.nobody = std::mem::take(self.me_mut());
        self.players.clear();
        self.npcs.clear();
        self.prayers = [false; 50];
        (self.click, self.input.pressed, self.input.held) = (0, 0, 0);
        (self.shop.open, self.bank.open, self.sleeping) = (false, false, false);
        self.friends.clear();
    }

    /// Goes back to the login screen.
    pub(super) fn reset_login(&mut self) {
        (self.system_update, self.logout_time) = (0, 0);
        (self.login.screen, self.logged_in) = (Screen::Welcome, false);
    }

    fn forget_login(&mut self) {
        self.login.user.clear();
        self.login.password.clear();
        self.reset_login();
    }

    pub(super) fn close_connection(&mut self) {
        self.send(ClientOp::CloseConnection, &Writer::new());
        if let Some(mut connection) = self.connection.take() {
            // Leaving anyway, so it does not matter whether this arrives.
            _ = connection.flush();
        }
        self.forget_login();
    }

    pub(super) fn lose_connection(&mut self) {
        self.system_update = 0;
        if self.logout_time != 0 {
            self.reset_login();
        } else {
            // The original also logs out after a retry that worked, which looks like a mistake.
            self.retries = RETRIES;
            self.start_join(true);
        }
    }

    pub(super) fn draw_login(&mut self) {
        self.welcomed = false;
        let s = &mut self.surface;
        s.interlace = false;
        s.black_screen();
        let time = self.timer * 2 % 3072;
        let pictures = [LOGO, LOGO + 1, MEDIA + 10];
        let at = (time / 1024) as usize;
        s.draw_sprite(0, 10, pictures[at]);
        if time % 1024 > 768 {
            s.draw_sprite_alpha(0, 10, pictures[(at + 1) % 3], time % 1024 - 768);
        }
        self.login.open_panel().draw(s, 0);
    }

    pub(super) fn draw_reconnecting(&mut self) {
        let s = &mut self.surface;
        s.draw_box(116, 147, 280, 50, 0);
        s.draw_box_edge(116, 147, 281, 51, 0xffffff);
        s.draw_string_centre("Connection lost! Please wait...", 256, 167, 4, 0xffffff);
        s.draw_string_centre("Attempting to re-establish", 256, 187, 4, 0xffffff);
    }
}
