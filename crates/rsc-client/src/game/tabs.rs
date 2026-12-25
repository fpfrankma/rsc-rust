//! The tabs in the top right corner.

use super::{
    Ask, Game, ITEMS, MEDIA, Message, WIDTH, menu::Action, names::{EQUIPMENT_STATS, QUESTS, SKILLS, SKILLS_SHORT},
};
use crate::{model::SINE_1024, surface::rgb};
use rsc_proto::{name, opcode::ClientOp};

const LEFT: i32 = WIDTH - 199;
const TOP: i32 = 36;
const WIDE: i32 = 196;

/// Staffs that stand in for each rune.
const STAFFS: [(i32, [usize; 3]); 4] =
    [(31, [197, 615, 682]), (32, [102, 616, 683]), (33, [101, 617, 684]), (34, [103, 618, 685])];

impl Game {
    pub(super) fn count_held(&self, id: usize) -> i32 {
        self.inventory.iter().filter(|slot| slot.id == id).fold(0, |sum, slot| sum.wrapping_add(slot.count))
    }

    fn has_runes(&self, rune: i32, count: i32) -> bool {
        let worn = |id: usize| self.inventory.iter().any(|slot| slot.id == id && slot.worn);
        STAFFS.iter().any(|(id, staffs)| *id == rune && staffs.iter().any(|&staff| worn(staff)))
            || self.count_held(rune as usize) >= count
    }

    /// Two tabs within a tab.
    fn draw_halves(&mut self, names: [&str; 2], open: usize) {
        for (half, name) in names.into_iter().enumerate() {
            let shade = if half == open { 220 } else { 160 };
            let left = LEFT + half as i32 * WIDE / 2;
            self.surface.draw_box_alpha(left, TOP, WIDE / 2, 24, rgb(shade, shade, shade), 128);
            self.surface.draw_string_centre(name, left + WIDE / 4, TOP + 16, 4, 0);
        }
    }

    fn halves_lines(&mut self) {
        self.surface.draw_line_horizontal(LEFT, TOP + 24, WIDE, 0);
        self.surface.draw_line_vertical(LEFT + WIDE / 2, TOP, 24, 0);
    }

    pub(super) fn draw_magic_tab(&mut self, active: bool) {
        let prayers = self.showing_prayers;
        let open = usize::from(prayers);
        self.surface.draw_sprite(LEFT - 49, 3, MEDIA + 4);
        self.draw_halves(["Magic", "Prayers"], open);
        self.surface.draw_box_alpha(LEFT, TOP + 24, WIDE, 90, rgb(220, 220, 220), 128);
        self.surface.draw_box_alpha(LEFT, TOP + 114, WIDE, 68, rgb(160, 160, 160), 128);
        self.halves_lines();
        self.surface.draw_line_horizontal(LEFT, TOP + 113, WIDE, 0);
        let list = self.magic_list;
        let lines = if prayers {
            self.defs.prayers.iter().zip(&self.prayers).map(|(prayer, on)| {
                let colour = if *on { "gre" } else if prayer.level > self.stats.base[5] { "bla" } else { "whi" };
                format!("@{colour}@Level {}: {}", prayer.level, prayer.name)
            }).collect()
        } else {
            self.defs.spells.iter().map(|spell| {
                let ready = spell.rune_ids.iter().zip(&spell.rune_counts).all(|(&id, &count)| self.has_runes(id, count));
                let too_hard = spell.level > self.stats.current[6];
                let colour = if too_hard { "bla" } else if ready { "yel" } else { "whi" };
                format!("@{colour}@Level {}: {}", spell.level, spell.name)
            }).collect()
        };
        self.magic_panel.set_lines(list, lines);
        self.magic_panel.draw(&mut self.surface, 0);
        let hovered = self.magic_panel.hovered(list);
        match hovered {
            None => {
                let kind = if prayers { "prayer" } else { "spell" };
                self.surface.draw_string(&format!("Point at a {kind} for a description"), LEFT + 2, TOP + 124, 1, 0);
            }
            Some(at) if prayers => {
                let (prayer, middle) = (&self.defs.prayers[at], LEFT + WIDE / 2);
                let s = &mut self.surface;
                s.draw_string_centre(&format!("Level {}: {}", prayer.level, prayer.name), middle, TOP + 130, 1, 0xffff00);
                s.draw_string_centre(&prayer.description, middle, TOP + 145, 0, 0xffffff);
                s.draw_string_centre(&format!("Drain rate: {}", prayer.drain), middle, TOP + 160, 1, 0);
            }
            Some(at) => {
                let defs = self.defs.clone();
                let spell = &defs.spells[at];
                let title = format!("Level {}: {}", spell.level, spell.name);
                self.surface.draw_string(&title, LEFT + 2, TOP + 124, 1, 0xffff00);
                self.surface.draw_string(&spell.description, LEFT + 2, TOP + 136, 0, 0xffffff);
                for (i, (&rune, &count)) in (0..).zip(spell.rune_ids.iter().zip(&spell.rune_counts)) {
                    let x = LEFT + 2 + i * 44;
                    self.surface.draw_sprite(x, TOP + 150, ITEMS + defs.items[rune as usize].sprite as usize);
                    let colour = if self.has_runes(rune, count) { "gre" } else { "red" };
                    let text = format!("@{colour}@{}/{count}", self.count_held(rune as usize));
                    self.surface.draw_string(&text, x, TOP + 150, 1, 0xffffff);
                }
            }
        }
        if !active || !self.over(LEFT..LEFT + 196, TOP..TOP + 182) {
            return;
        }
        self.magic_panel.mouse(self.input.x, self.input.y, self.input.pressed, self.input.held);
        if self.click == 1 {
            let x = self.input.x - LEFT;
            if self.input.y <= TOP + 24 && (x < 98 && prayers || x > 98 && !prayers) {
                self.showing_prayers = !prayers;
                self.magic_panel.reset_list(list);
            }
            // Switching tabs empties the list, so this cannot also pick a line.
            match self.magic_panel.hovered(list) {
                Some(at) if prayers => self.click_prayer(at),
                Some(at) => self.click_spell(at),
                None => {}
            }
        }
        self.click = 0;
    }

    fn click_spell(&mut self, at: usize) {
        let spell = &self.defs.spells[at];
        if spell.level > self.stats.current[6] {
            self.message("Your magic ability is not high enough for this spell", Message::Game);
        } else if !spell.rune_ids.iter().zip(&spell.rune_counts).all(|(&id, &count)| self.has_runes(id, count)) {
            self.message("You don't have all the reagents you need for this spell", Message::Game);
        } else {
            (self.selected_spell, self.selected_item) = (Some(at), None);
        }
    }

    fn click_prayer(&mut self, at: usize) {
        if self.defs.prayers[at].level > self.stats.base[5] {
            self.message("Your prayer ability is not high enough for this prayer", Message::Game);
        } else if self.stats.current[5] == 0 {
            self.message("You have run out of prayer points. Return to a church to recharge", Message::Game);
        } else {
            let on = !self.prayers[at];
            self.prayers[at] = on;
            self.send_bytes(if on { ClientOp::PrayerOn } else { ClientOp::PrayerOff }, &[at as i32]);
            self.play(if on { "prayeron" } else { "prayeroff" });
        }
    }

    pub(super) fn draw_stats_tab(&mut self, active: bool) {
        const TALL: i32 = 275;
        self.surface.draw_sprite(LEFT - 49, 3, MEDIA + 3);
        self.draw_halves(["Stats", "Quests"], usize::from(self.showing_quests));
        self.surface.draw_box_alpha(LEFT, TOP + 24, WIDE, TALL - 24, rgb(220, 220, 220), 128);
        self.halves_lines();
        if self.showing_quests {
            let quests = QUESTS.iter().zip(&self.stats.quests_done);
            let quests = quests.map(|(name, done)| format!("{}{name}", if *done { "@gre@" } else { "@red@" }));
            let lines = std::iter::once("@whi@Quest-list (green=completed)".to_owned()).chain(quests).collect();
            self.quest_panel.set_lines(self.quest_list, lines);
            self.quest_panel.draw(&mut self.surface, 0);
        } else {
            self.draw_stats();
        }
        if !active || !self.over(LEFT..LEFT + WIDE, TOP..TOP + TALL) {
            return;
        }
        if self.showing_quests {
            self.quest_panel.mouse(self.input.x, self.input.y, self.input.pressed, self.input.held);
        }
        if self.input.y <= TOP + 24 && self.click == 1 {
            match self.input.x - LEFT {
                ..98 => self.showing_quests = false,
                98 => {}
                _ => self.showing_quests = true,
            }
        }
    }

    fn draw_stats(&mut self) {
        let (left, right) = (LEFT + 5, LEFT + WIDE / 2 - 5);
        let mut pointed = None;
        self.surface.draw_string("Skills", left, 72, 3, 0xffff00);
        for (skill, name) in SKILLS_SHORT.iter().enumerate() {
            let (column, row) = (skill / 9, skill as i32 % 9);
            let y = [85, 72][column] + row * 13;
            let across = [LEFT + 4..LEFT + 90, LEFT + 90..LEFT + 196][column].clone();
            let over = self.over(across, y - 11..y + 2);
            if over {
                pointed = Some(skill);
            }
            let text = format!("{}:@yel@{}/{}", name, self.stats.current[skill], self.stats.base[skill]);
            self.surface.draw_string(&text, [left, right][column], y, 1, if over { 0xff0000 } else { 0xffffff });
        }
        let s = &mut self.surface;
        s.draw_string(&format!("Quest Points:@yel@{}", self.stats.quest_points), right, 189, 1, 0xffffff);
        s.draw_string(&format!("Fatigue: @yel@{}%", self.stats.fatigue * 100 / 750), left, 201, 1, 0xffffff);
        s.draw_string("Equipment Status", left, 222, 3, 0xffff00);
        for (i, name) in EQUIPMENT_STATS.into_iter().enumerate() {
            let (x, y) = ([left, LEFT + WIDE / 2 + 25][i / 3], 234 + i as i32 % 3 * 13);
            s.draw_string(&format!("{name}:@yel@{}", self.stats.equipment[i]), x, y, 1, 0xffffff);
        }
        s.draw_line_horizontal(LEFT, 264, WIDE, 0);
        let lines = if let Some(skill) = pointed {
            let experience = self.stats.experience[skill];
            let next = self.experience_table[..98].iter().rposition(|needed| experience >= *needed);
            let next = self.experience_table[next.map_or(0, |level| level + 1)];
            [
                format!("{} skill", SKILLS[skill]),
                format!("Total xp: {}", experience / 4),
                format!("Next level at: {}", next / 4),
            ]
        } else {
            [
                "Overall levels".to_owned(),
                format!("Skill total: {}", self.stats.base.iter().sum::<i32>()),
                format!("Combat level: {}", self.me().level),
            ]
        };
        for (i, line) in (0..).zip(&lines) {
            self.surface.draw_string(line, left, 279 + i * 12, 1, if i == 0 { 0xffff00 } else { 0xffffff });
        }
    }

    pub(super) fn draw_options_tab(&mut self, active: bool) {
        self.surface.draw_sprite(LEFT - 49, 3, MEDIA + 6);
        for (y, height, shade) in [(36, 65, 181), (101, 65, 201), (166, 95, 181), (261, 40, 201)] {
            self.surface.draw_box_alpha(LEFT, y, WIDE, height, rgb(shade, shade, shade), 160);
        }
        let on_line = |game: &Self, y: i32| game.over(LEFT + 4..LEFT + 3 + WIDE, y - 11..y + 4);
        let choose = |on: bool, [yes, no]: [&'static str; 2]| if on { yes } else { no };
        let (options, members) = (self.options, self.members);
        let mut line = |text: &str, y: i32, font: usize, colour: i32| {
            self.surface.draw_string(text, LEFT + 3, y, font, colour);
        };
        line("Game options - click to toggle", 51, 1, 0);
        let camera = choose(options.auto_camera, ["@gre@Auto", "@red@Manual"]);
        line(&format!("Camera angle mode - {camera}"), 66, 1, 0xffffff);
        line(&format!("Mouse buttons - {}", choose(options.one_button, ["@red@One", "@gre@Two"])), 81, 1, 0xffffff);
        if members {
            line(&format!("Sound effects - {}", choose(options.sound_off, ["@red@off", "@gre@on"])), 96, 1, 0xffffff);
        }
        line("To change your contact details,", 111, 0, 0xffffff);
        line("password, recovery questions, etc..", 126, 0, 0xffffff);
        line("please select 'account management'", 141, 0, 0xffffff);
        line("from the runescape.com front page", 156, 0, 0xffffff);
        line("Privacy settings. Will be applied to", 176, 1, 0);
        line("all people not on your friends list", 191, 1, 0);
        let settings = ["chat messages", "private messages", "trade requests", "duel requests"];
        for (i, (name, on)) in settings.into_iter().zip(self.privacy).enumerate() {
            if i < 3 || members {
                line(&format!("Block {name}: {}", choose(on, ["@gre@<on>", "@red@<off>"])), 206 + i as i32 * 15, 1, 0xffffff);
            }
        }
        line("Always logout when you finish", 271, 1, 0);
        let colour = if on_line(self, 286) { 0xffff00 } else { 0xffffff };
        self.surface.draw_string("Click here to logout", LEFT + 3, 286, 1, colour);
        if !active || !self.over(LEFT..LEFT + 196, TOP..TOP + 265) {
            return;
        }
        if std::mem::take(&mut self.click) != 1 {
            return;
        }
        if on_line(self, 66) {
            self.options.auto_camera = !options.auto_camera;
            self.send_bytes(ClientOp::SettingsGame, &[0, (!options.auto_camera).into()]);
        }
        if on_line(self, 81) {
            self.options.one_button = !options.one_button;
            self.send_bytes(ClientOp::SettingsGame, &[2, (!options.one_button).into()]);
        }
        if members && on_line(self, 96) {
            self.options.sound_off = !options.sound_off;
            self.send_bytes(ClientOp::SettingsGame, &[3, (!options.sound_off).into()]);
        }
        for i in 0..if members { 4 } else { 3 } {
            if on_line(self, 206 + i as i32 * 15) {
                self.privacy[i] = !self.privacy[i];
                let settings = self.privacy.map(i32::from);
                self.send_bytes(ClientOp::SettingsPrivacy, &settings);
            }
        }
        if on_line(self, 286) {
            self.log_out();
        }
    }

    /// Opens the tab under the mouse, and closes the open one when the mouse leaves it.
    pub(super) fn choose_tab(&mut self) {
        let icon_height = if self.tab == 0 { 35 } else { 26 };
        let over = (1..=6).find(|tab| {
            let right = WIDTH - 3 - 33 * (tab - 1);
            self.over(right - 32..right, 3..icon_height)
        });
        if let Some(tab) = over {
            if tab == 2 && self.tab != 2 {
                // Turns and scales the map a little, to confuse programs that read it.
                self.map_wobble = [self.random.below(13) - 6, self.random.below(23) - 11];
            }
            self.tab = tab;
        }
        let (left, bottom) = match self.tab {
            1 => (WIDTH - 248, 240),
            3 => (LEFT, 316),
            6 => (LEFT, 311),
            _ => (LEFT, 240),
        };
        if self.input.x < left || self.input.y > bottom {
            self.tab = 0;
        }
    }

    pub(super) fn draw_inventory_tab(&mut self, active: bool) {
        const LEFT: i32 = WIDTH - 248;
        self.surface.draw_sprite(LEFT, 3, MEDIA + 1);
        for i in 0..30 {
            let (x, y) = (LEFT + i as i32 % 5 * 49, TOP + i as i32 / 5 * 34);
            let slot = self.inventory.get(i).copied();
            let colour = if slot.is_some_and(|slot| slot.worn) { 0xff0000 } else { rgb(181, 181, 181) };
            self.surface.draw_box_alpha(x, y, 49, 34, colour, 128);
            if let Some(slot) = slot {
                self.draw_item(x, y, slot.id);
                if self.defs.items[slot.id].stackable == 0 {
                    self.surface.draw_string(&slot.count.to_string(), x + 1, y + 10, 1, 0xffff00);
                }
            }
        }
        for column in 1..=4 {
            self.surface.draw_line_vertical(LEFT + column * 49, TOP, 204, 0);
        }
        for row in 1..=5 {
            self.surface.draw_line_horizontal(LEFT, TOP + row * 34, 245, 0);
        }
        if !active || !self.over(LEFT..LEFT + 248, TOP..TOP + 204) {
            return;
        }
        let at = (self.input.x - LEFT) / 49 + (self.input.y - TOP) / 34 * 5;
        let Some(slot) = self.inventory.get(at as usize) else { return };
        let item = &self.defs.items[slot.id];
        let target = format!("@lre@{}", item.name);
        let menu = &mut self.menu;
        if let Some(spell) = self.selected_spell {
            let ids = [at, spell as i32, 0];
            let spell = &self.defs.spells[spell];
            if spell.kind == 3 {
                menu.add(Action::CastOnItem, format!("Cast {} on", spell.name), &target, [0; 2], ids);
            }
            return;
        }
        if let Some(held) = self.selected_item {
            let text = format!("Use {} with", self.selected_item_name);
            menu.add(Action::UseOnItem, text, &target, [0; 2], [at, held as i32, 0]);
            return;
        }
        let mut add = |action, text: &str, id| menu.add(action, text, &target, [0; 2], [id, 0, 0]);
        if slot.worn {
            add(Action::TakeOff, "Remove", at);
        } else if item.wearable != 0 {
            add(Action::Wear, if item.wearable & 24 != 0 { "Wield" } else { "Wear" }, at);
        }
        if !item.command.is_empty() {
            add(Action::ItemCommand, &item.command, at);
        }
        add(Action::Use, "Use", at);
        add(Action::Drop, "Drop", at);
        add(Action::ExamineItem, "Examine", slot.id as i32);
    }

    pub(super) fn draw_map_tab(&mut self, active: bool) {
        const LEFT: i32 = WIDTH - 159;
        const MIDDLE: [i32; 2] = [LEFT + 78, TOP + 76];
        self.surface.draw_sprite(LEFT - 89, 3, MEDIA + 2);
        self.surface.draw_box(LEFT, TOP, 156, 152, 0);
        self.surface.set_bounds(LEFT, TOP, LEFT + 156, TOP + 152);
        let scale = 192 + self.map_wobble[1];
        let rotation = (self.camera.rotation + self.map_wobble[0]) & 255;
        let angle = ((1024 - rotation * 4) & 0x3ff) as usize;
        let (sine, cosine) = (SINE_1024[angle], SINE_1024[angle + 1024]);
        let (me_x, me_y) = (self.me().x, self.me().y);
        // From fine units relative to the player to pixels relative to the middle of the map.
        let place = |x: i32, y: i32| {
            let (x, y) = (x * 3 * scale / 2048, y * 3 * scale / 2048);
            [(y * sine + x * cosine) >> 18, (y * cosine - x * sine) >> 18]
        };
        let [x, y] = place(me_x - 6040, me_y - 6040);
        self.surface.draw_sprite_rotated(MIDDLE[0] - x, MIDDLE[1] + y, MEDIA - 1, (rotation + 64) & 255, scale);
        let check = &mut self.map_check;
        if scale == 192 && (rotation ^ check.compass) & 63 == 0 { check.steady += 1 } else { check.wobbly += 1 }
        check.compass = (self.camera.rotation + 128) & 255;
        let mut dot = |x: i32, y: i32, colour: i32| {
            let [x, y] = place(x - me_x, y - me_y);
            let (x, y) = (MIDDLE[0] + x, MIDDLE[1] - y);
            for (dx, dy) in [(0, 0), (-1, 0), (1, 0), (0, -1), (0, 1)] {
                self.surface.set_pixel(x + dx, y + dy, colour);
            }
        };
        for object in &self.objects {
            dot(object.x * 128 + 64, object.y * 128 + 64, 0xffff);
        }
        for item in &self.ground_items {
            dot(item.x * 128 + 64, item.y * 128 + 64, 0xff0000);
        }
        for npc in self.npcs.iter() {
            dot(npc.x, npc.y, 0xffff00);
        }
        for player in self.players.iter() {
            let friend = self.friends.iter().any(|friend| friend.hash == player.hash && friend.world == 255);
            dot(player.x, player.y, if friend { 0xff00 } else { 0xffffff });
        }
        self.surface.draw_circle(MIDDLE[0], MIDDLE[1], 2, 0xffffff, 255);
        self.surface.draw_sprite_rotated(LEFT + 19, 55, MEDIA + 24, (self.camera.rotation + 128) & 255, 128);
        self.surface.reset_bounds();
        if !active || !self.over(LEFT..LEFT + 156, TOP..TOP + 152) {
            return;
        }
        if std::mem::take(&mut self.click) == 1 {
            let [x, y] = [self.input.x - MIDDLE[0], self.input.y - MIDDLE[1]].map(|at| at * 16384 / (3 * scale));
            let (x, y) = ((y * sine + x * cosine) >> 15, (y * cosine - x * sine) >> 15);
            let tile = ((x + me_x) / 128, (me_y - y) / 128);
            self.walk_anyway(tile, tile, false, false);
        }
    }

    pub(super) fn draw_friends_tab(&mut self, active: bool) {
        const TALL: i32 = 182;
        let ignoring = self.showing_ignored;
        self.surface.draw_sprite(LEFT - 49, 3, MEDIA + 5);
        self.draw_halves(["Friends", "Ignore"], usize::from(ignoring));
        self.surface.draw_box_alpha(LEFT, TOP + 24, WIDE, TALL - 24, rgb(220, 220, 220), 128);
        self.halves_lines();
        self.surface.draw_line_horizontal(LEFT, TOP + TALL - 16, WIDE, 0);
        // The wide end keeps the whole line under the mouse.
        let line = |colour: &str, hash: i64| {
            format!("@{colour}@{}~439~@whi@Remove         WWWWWWWWWW", name::decode(hash))
        };
        let lines = if ignoring {
            self.ignored.iter().map(|&hash| line("yel", hash)).collect()
        } else {
            self.friends.iter().map(|friend| line(match friend.world {
                255 => "gre",
                0 => "red",
                _ => "yel",
            }, friend.hash)).collect()
        };
        let list = self.friends_list;
        self.friends_panel.set_lines(list, lines);
        self.friends_panel.draw(&mut self.surface, 0);
        let pointed = self.friends_panel.hovered(list).filter(|_| self.input.x < 489);
        let removing = self.input.x > 429;
        let hint = match pointed {
            Some(at) if ignoring && removing => format!("Click to remove {}", name::decode(self.ignored[at])),
            _ if ignoring => "Blocking messages from:".to_owned(),
            None => "Click a name to send a message".to_owned(),
            Some(at) => {
                let friend = self.friends[at];
                let name = name::decode(friend.hash);
                match friend.world {
                    _ if removing => format!("Click to remove {name}"),
                    255 => format!("Click to message {name}"),
                    0 => format!("{name} is offline"),
                    world @ ..200 => format!("{name} is on world {}", world - 9),
                    world => format!("{name} is on classic {}", world - 219),
                }
            }
        };
        let middle = LEFT + WIDE / 2;
        self.surface.draw_string_centre(&hint, middle, TOP + 35, 1, 0xffffff);
        let over = self.over(LEFT + 1..LEFT + WIDE, TOP + TALL - 15..TOP + TALL);
        let text = if ignoring { "Click here to add a name" } else { "Click here to add a friend" };
        self.surface.draw_string_centre(text, middle, TOP + TALL - 3, 1, if over { 0xffff00 } else { 0xffffff });
        if !active || !self.over(LEFT..LEFT + 196, TOP..TOP + TALL) {
            return;
        }
        self.friends_panel.mouse(self.input.x, self.input.y, self.input.pressed, self.input.held);
        if std::mem::take(&mut self.click) != 1 {
            return;
        }
        let (x, y) = (self.input.x - LEFT, self.input.y - TOP);
        if y <= 24 && (x < 98 && ignoring || x > 98 && !ignoring) {
            self.showing_ignored = !ignoring;
            self.friends_panel.reset_list(list);
        } else if let Some(at) = pointed {
            if ignoring && removing {
                self.remove_ignored(self.ignored[at]);
            } else if !ignoring && removing {
                self.remove_friend(self.friends[at].hash);
            } else if !ignoring && self.friends[at].world != 0 {
                self.asking = Some(Ask::Message(self.friends[at].hash));
                self.input.clear_message();
            }
        }
        if y > 166 {
            self.asking = Some(if self.showing_ignored { Ask::Ignored } else { Ask::Friend });
            self.input.clear_line();
        }
    }
}
