//! Boxes that open over the game.

use super::{Ask, Game, ITEMS, MEDIA, Message, Tab, names::REPORTS, paint::Overhead};
use crate::surface::rgb;
use rsc_proto::{chat, name, opcode::ClientOp, packet::Writer};

impl Game {
    fn draw_combat_style(&mut self) {
        const LEFT: i32 = 7;
        const TOP: i32 = 15;
        const WIDTH: i32 = 175;
        if self.click != 0 {
            for style in 0..4 {
                if self.over(LEFT + 1..LEFT + WIDTH, TOP + style * 20 + 21..TOP + style * 20 + 40) {
                    self.combat_style = style;
                    self.click = 0;
                    self.send_bytes(ClientOp::CombatStyle, &[style]);
                    break;
                }
            }
        }
        let lines = [
            ("Select combat style", 0xffffff), ("Controlled (+1 of each)", 0), ("Aggressive (+3 strength)", 0),
            ("Accurate   (+3 attack)", 0), ("Defensive  (+3 defense)", 0),
        ];
        for i in 0..5 {
            let colour = if i == self.combat_style + 1 { rgb(255, 0, 0) } else { rgb(190, 190, 190) };
            self.surface.draw_box_alpha(LEFT, TOP + i * 20, WIDTH, 20, colour, 128);
            self.surface.draw_line_horizontal(LEFT, TOP + i * 20, WIDTH, 0);
            self.surface.draw_line_horizontal(LEFT, TOP + i * 20 + 20, WIDTH, 0);
        }
        for (i, (line, colour)) in (0..).zip(lines) {
            self.surface.draw_string_centre(line, LEFT + WIDTH / 2, TOP + 16 + i * 20, 3, colour);
        }
    }

    fn draw_logging_out(&mut self) {
        self.surface.draw_box(126, 137, 260, 60, 0);
        self.surface.draw_box_edge(126, 137, 260, 60, 0xffffff);
        self.surface.draw_string_centre("Logging out...", 256, 173, 5, 0xffffff);
    }

    /// A message from the server in a box of its own.
    fn draw_notice(&mut self) {
        let Some((text, tall)) = &self.notice else { return };
        let (width, height) = (400, if *tall { 300 } else { 100 });
        let (left, top) = (256 - width / 2, 167 - height / 2);
        self.surface.draw_box(left, top, width, height, 0);
        self.surface.draw_box_edge(left, top, width, height, 0xffffff);
        self.surface.draw_paragraph(text, 256, top + 20, 1, 0xffffff, width - 40);
        let y = 157 + height / 2;
        let over = self.over(107..406, y - 11..y + 1);
        self.surface.draw_string_centre("Click here to close window", 256, y, 1, if over { 0xff0000 } else { 0xffffff });
        if std::mem::take(&mut self.click) == 1 {
            // Beside the box is not enough. The mouse has to be past a corner.
            let past = !(left..=left + width).contains(&self.input.x) && !(top..=top + height).contains(&self.input.y);
            if over || past {
                self.notice = None;
            }
        }
    }

    fn draw_report_name(&mut self) {
        if !self.input.line_done.is_empty() {
            let name = std::mem::take(&mut self.input.line_done);
            self.input.line.clear();
            let name = name.trim();
            if !name.is_empty() {
                let mut w = Writer::new();
                w.i64(name::encode(name)).u8(self.report.offence).u8(self.report.mute.into());
                self.send(ClientOp::ReportAbuse, &w);
            }
            self.report.step = 0;
            return;
        }
        let s = &mut self.surface;
        s.draw_box(56, 130, 400, 100, 0);
        s.draw_box_edge(56, 130, 400, 100, 0xffffff);
        s.draw_string_centre("Now type the name of the offending player, and press enter", 256, 160, 1, 0xffff00);
        s.draw_string_centre(&format!("Name: {}*", self.input.line), 256, 178, 4, 0xffffff);
        if self.moderator {
            let (state, colour) = if self.report.mute { ("<ON>", 0xff8000) } else { ("<OFF>", 0xffffff) };
            let text = format!("Moderator option: Mute player for 48 hours: {state}");
            self.surface.draw_string_centre(&text, 256, 207, 1, colour);
            if self.click == 1 && self.over(107..406, 195..209) {
                self.click = 0;
                self.report.mute = !self.report.mute;
            }
        }
        let over = self.over(197..316, 210..224);
        self.surface.draw_string_centre("Click here to cancel", 256, 222, 1, if over { 0xffff00 } else { 0xffffff });
        if self.click == 1 && (over || !self.over(56..457, 130..231)) {
            self.click = 0;
            self.report.step = 0;
        }
    }

    pub(super) fn message(&mut self, text: &str, kind: Message) {
        let mut text = text.to_owned();
        if let Message::Chat | Message::Border | Message::Private = kind {
            while text.chars().count() > 5 && text.starts_with('@') && text.chars().nth(4) == Some('@') {
                text = text.chars().skip(5).collect();
            }
            if let Some((name, _)) = text.split_once(':')
                && self.ignored.contains(&name::encode(name))
            {
                return;
            }
        }
        let colour = match kind {
            Message::Chat => "@yel@",
            Message::Game | Message::Border => "@whi@",
            Message::Private => "@cya@",
            Message::Quest => "",
        };
        text.insert_str(0, colour);
        let chat = &mut self.chat;
        if chat.tab != Tab::All {
            let home = match kind {
                Message::Game | Message::Border => Tab::All,
                Message::Chat => Tab::Chat,
                Message::Quest => Tab::Quest,
                Message::Private => Tab::Private,
            };
            if home != chat.tab {
                chat.flash[home as usize] = 200;
                if let Message::Game | Message::Private = kind {
                    chat.tab = Tab::All;
                }
            }
        }
        chat.recent.rotate_right(1);
        chat.recent[0] = (text.clone(), 300);
        match kind {
            Message::Chat => chat.panel.log(chat.history, &text),
            Message::Quest => chat.panel.log(chat.quest, &text),
            Message::Private => chat.panel.log(chat.private, &text),
            Message::Game | Message::Border => {}
        }
    }

    /// Draws whatever is open over the game. Only one of these at a time.
    pub(super) fn draw_interface(&mut self) {
        let calm = self.combat_time == 0;
        if self.logout_time != 0 {
            self.draw_logging_out();
        } else if self.welcome.is_some() {
            self.draw_welcome();
        } else if self.notice.is_some() {
            self.draw_notice();
        } else if self.wilderness_warning == 1 {
            self.draw_wilderness_warning();
        } else if self.bank.open && calm {
            self.draw_bank();
        } else if self.shop.open && calm {
            self.draw_shop();
        } else if self.trade.confirming {
            self.draw_deal_confirm(false);
        } else if self.trade.open {
            self.draw_trade();
        } else if self.duel.confirming {
            self.draw_deal_confirm(true);
        } else if self.duel.open {
            self.draw_duel();
        } else if self.report.step == 1 {
            self.draw_report_offence();
        } else if self.report.step == 2 {
            self.draw_report_name();
        } else if self.asking.is_some() {
            self.draw_question();
        } else {
            self.draw_tabs_and_menus();
        }
        self.click = 0;
    }

    fn draw_tabs_and_menus(&mut self) {
        if self.choices.open {
            self.draw_choices();
        }
        if let 8 | 9 = self.me().facing {
            self.draw_combat_style();
        }
        self.choose_tab();
        let active = !self.choices.open && !self.menu.open;
        if active {
            self.menu.items.clear();
        }
        match self.tab {
            0 if active => self.list_choices(),
            1 => self.draw_inventory_tab(active),
            2 => self.draw_map_tab(active),
            3 => self.draw_stats_tab(active),
            4 => self.draw_magic_tab(active),
            5 => self.draw_friends_tab(active),
            6 => self.draw_options_tab(active),
            _ => {}
        }
        if self.choices.open {
            return;
        }
        if !self.menu.open {
            self.offer_choices();
        }
        if self.menu.open {
            self.draw_menu();
        }
    }

    /// Answers to pick from while talking to someone.
    fn draw_choices(&mut self) {
        let choice = |game: &Self, at: usize| {
            let (width, top) = (game.surface.text_width(&game.choices.list[at], 1), at as i32 * 12);
            game.input.x < width && (top + 1..top + 12).contains(&game.input.y)
        };
        let count = self.choices.list.len();
        if std::mem::take(&mut self.click) != 0 {
            self.choices.open = false;
            if let Some(at) = (0..count).find(|&at| choice(self, at)) {
                self.send_bytes(ClientOp::ChooseOption, &[at as i32]);
            }
            return;
        }
        for at in 0..count {
            let colour = if choice(self, at) { 0xff0000 } else { 0xffff };
            self.surface.draw_string(&self.choices.list[at], 6, 12 + at as i32 * 12, 1, colour);
        }
    }

    fn draw_menu(&mut self) {
        let (left, top, width, height) = (self.menu.x, self.menu.y, self.menu.width, self.menu.height);
        let on_line = |game: &Self, at: usize| {
            let y = top + 27 + at as i32 * 15;
            game.over(left + 1..left - 1 + width, y - 11..y + 4)
        };
        let count = self.menu.order.len();
        if std::mem::take(&mut self.click) != 0 {
            self.menu.open = false;
            if let Some(at) = (0..count).find(|&at| on_line(self, at)) {
                self.choose(self.menu.order[at]);
            }
            return;
        }
        if !self.over(left - 10..left + width + 11, top - 10..top + height + 11) {
            self.menu.open = false;
            return;
        }
        self.surface.draw_box_alpha(left, top, width, height, 0xd0d0d0, 160);
        self.surface.draw_string("Choose option", left + 2, top + 12, 1, 0xffff);
        for at in 0..count {
            let colour = if on_line(self, at) { 0xffff00 } else { 0xffffff };
            let choice = &self.menu.items[self.menu.order[at]];
            let text = format!("{} {}", choice.text, choice.target);
            self.surface.draw_string(&text, left + 2, top + 27 + at as i32 * 15, 1, colour);
        }
    }

    fn draw_wilderness_warning(&mut self) {
        self.surface.draw_box(86, 77, 340, 180, 0);
        self.surface.draw_box_edge(86, 77, 340, 180, 0xffffff);
        self.surface.draw_string_centre("Warning! Proceed with caution", 256, 97, 4, 0xff0000);
        for (y, text) in [
            (123, "If you go much further north you will enter the"),
            (136, "wilderness. This a very dangerous area where"),
            (149, "other players can attack you!"),
            (171, "The further north you go the more dangerous it"),
            (184, "becomes, but the more treasure you will find."),
            (206, "In the wilderness an indicator at the bottom-right"),
            (219, "of the screen will show the current level of danger"),
        ] {
            self.surface.draw_string_centre(text, 256, y, 1, 0xffffff);
        }
        let over = self.over(182..331, 230..242);
        self.surface.draw_string_centre("Click here to close window", 256, 241, 1, if over { 0xff0000 } else { 0xffffff });
        if std::mem::take(&mut self.click) != 0 && (over || !self.over(86..427, 77..258)) {
            self.wilderness_warning = 2;
        }
    }

    fn draw_report_offence(&mut self) {
        let row = |at: i32| 135 + at * 14;
        // The rows overlap by a pixel, and the lower one wins.
        let pointed = (0..12).rev().find(|&at| self.over(67..446, row(at) - 12..row(at) + 3));
        self.report.offence = pointed.map_or(0, |at| at + 1);
        if std::mem::take(&mut self.click) != 0 {
            if pointed.is_some() {
                self.report.step = 2;
                self.input.clear_line();
                return;
            }
            if !self.over(56..457, 35..326) || self.over(67..446, 303..323) {
                self.report.step = 0;
                return;
            }
        }
        self.surface.draw_box(56, 35, 400, 290, 0);
        self.surface.draw_box_edge(56, 35, 400, 290, 0xffffff);
        for (y, text, colour) in [
            (50, "This form is for reporting players who are breaking our rules", 0xffffff),
            (65, "Using it sends a snapshot of the last 60 secs of activity to us", 0xffffff),
            (80, "If you misuse this form, you will be banned.", 0xff8000),
            (105, "First indicate which of our 12 rules is being broken. For a detailed", 0xffff00),
            (120, "explanation of each rule please read the manual on our website.", 0xffff00),
        ] {
            self.surface.draw_string_centre(text, 256, y, 1, colour);
        }
        for (at, text) in (0..).zip(REPORTS) {
            let on = pointed == Some(at);
            if on {
                self.surface.draw_box_edge(66, row(at) - 12, 380, 15, 0xffffff);
            }
            self.surface.draw_string_centre(text, 256, row(at), 1, if on { 0xff8000 } else { 0xffffff });
        }
        let over = self.over(197..316, 304..323);
        self.surface.draw_string_centre("Click here to cancel", 256, 318, 1, if over { 0xffff00 } else { 0xffffff });
    }

    /// Asks for a name or a private message.
    fn draw_question(&mut self) {
        let Some(asking) = self.asking else { return };
        let (left, width) = if let Ask::Message(_) = asking { (6, 500) } else { (106, 300) };
        let cancel = self.over(237..276, 194..213);
        if std::mem::take(&mut self.click) != 0 && (cancel || !self.over(left..left + width + 1, 145..216)) {
            self.asking = None;
            return;
        }
        let question = match asking {
            Ask::Friend => "Enter name to add to friends list".to_owned(),
            Ask::Ignored => "Enter name to add to ignore list".to_owned(),
            Ask::Message(to) => format!("Enter message to send to {}", name::decode(to)),
        };
        let typed = if let Ask::Message(_) = asking { &self.input.message } else { &self.input.line };
        self.surface.draw_box(left, 145, width, 70, 0);
        self.surface.draw_box_edge(left, 145, width, 70, 0xffffff);
        self.surface.draw_string_centre(&question, 256, 165, 4, 0xffffff);
        self.surface.draw_string_centre(&format!("{typed}*"), 256, 185, 4, 0xffffff);
        if let Ask::Message(to) = asking {
            if !self.input.message_done.is_empty() {
                let packed = chat::encode(&self.input.message_done);
                self.input.clear_message();
                self.asking = None;
                let mut w = Writer::new();
                w.i64(to).bytes(&packed);
                self.send(ClientOp::PrivateMessage, &w);
                let text = self.filter.filter(&chat::decode(&packed));
                self.server_message(&format!("@pri@You tell {}: {text}", name::decode(to)));
            }
        } else if !self.input.line_done.is_empty() {
            let typed = std::mem::take(&mut self.input.line_done);
            let typed = typed.trim();
            self.input.clear_line();
            self.asking = None;
            if !typed.is_empty() && name::encode(typed) != self.me().hash {
                if asking == Ask::Friend { self.add_friend(typed) } else { self.add_ignored(typed) }
            }
        }
        self.surface.draw_string_centre("Cancel", 256, 208, 1, if cancel { 0xffff00 } else { 0xffffff });
    }

    fn draw_welcome(&mut self) {
        let Some(welcome) = self.welcome else { return };
        let ago = |days: i32, [today, yesterday]: [&str; 2]| match days {
            0 => today.to_owned(),
            1 => yesterday.to_owned(),
            days => format!("{days} days ago"),
        };
        // The lines of each part, with their colours.
        let mut parts = Vec::new();
        if welcome.last_ip != 0 {
            let [a, b, c, d] = welcome.last_ip.to_be_bytes();
            let when = ago(welcome.last_days, ["earlier today", "yesterday"]);
            parts.push((0xffffff, vec![format!("You last logged in {when}"), format!("from: {a}.{b}.{c}.{d}")]));
        }
        if welcome.unread > 0 {
            let count = welcome.unread - 1;
            let last = if count == 0 {
                "You have @yel@0@whi@ unread messages in your message-centre".to_owned()
            } else {
                format!("You have @gre@{count} unread messages @whi@in your message-centre")
            };
            parts.push((0xffffff, vec![
                "Jagex staff will NEVER email you. We use the".to_owned(),
                "message-centre on this website instead.".to_owned(),
                last,
            ]));
        }
        if welcome.recovery_days != 201 {
            let [first, second] = if welcome.recovery_days == 200 {
                [
                    "You have not yet set any password recovery questions.".to_owned(),
                    "We strongly recommend you do so now to secure your account.".to_owned(),
                ]
            } else {
                let when = ago(welcome.recovery_days, ["Earlier today", "Yesterday"]);
                [
                    format!("{when} you changed your recovery questions"),
                    "If you do not remember making this change then cancel it immediately".to_owned(),
                ]
            };
            let third = "Do this from the 'account management' area on our front webpage".to_owned();
            parts.push((0xff8000, vec![first, second, third]));
        }
        let height = 65 + parts.iter().map(|(_, lines)| lines.len() as i32 * 15 + 15).sum::<i32>();
        let top = 167 - height / 2;
        let title = format!("Welcome to RuneScape {}", self.login.user);
        self.surface.draw_box(56, top, 400, height, 0);
        self.surface.draw_box_edge(56, top, 400, height, 0xffffff);
        self.surface.draw_string_centre(&title, 256, top + 20, 4, 0xffff00);
        let mut y = top + 50;
        for (colour, lines) in parts {
            for line in lines {
                self.surface.draw_string_centre(&line, 256, y, 1, colour);
                y += 15;
            }
            y += 15;
        }
        let over = self.over(107..406, y - 11..y + 1);
        self.surface.draw_string_centre("Click here to close window", 256, y, 1, if over { 0xff0000 } else { 0xffffff });
        if std::mem::take(&mut self.click) == 1 {
            let past = !(86..=426).contains(&self.input.x) && !(top..=167 + height / 2).contains(&self.input.y);
            if over || past {
                self.welcome = None;
            }
        }
    }

    pub(super) fn draw_overhead(&mut self, mut overhead: Overhead) {
        let line = self.surface.text_height(1);
        for i in 0..overhead.speech.len() {
            let (before, after) = overhead.speech.split_at_mut(i);
            let this = &mut after[0];
            // Moves up until it covers nothing drawn before it.
            loop {
                let mut moved = false;
                for other in before.iter() {
                    let above = other.y - line - this.height;
                    if this.y + this.height > other.y - line && this.y - line < other.y + other.height
                        && this.x - this.half_width < other.x + other.half_width
                        && this.x + this.half_width > other.x - other.half_width && above < this.y
                    {
                        this.y = above;
                        moved = true;
                    }
                }
                if !moved {
                    break;
                }
            }
            self.surface.draw_paragraph(&this.text, this.x, this.y, 1, 0xffff00, 300);
        }
        for (x, y, scale, item) in overhead.items {
            let part = |of: i32| of * scale / 100;
            let (width, height) = (part(39), part(27));
            self.surface.draw_sprite_scaled_alpha(x - width / 2, y - height, width, height, MEDIA + 9, 85);
            let (item, item_width, item_height) = (&self.defs.items[item], part(36), part(24));
            let top = y - height + height / 2 - item_height / 2;
            let sprite = ITEMS + item.sprite as usize;
            self.surface.draw_sprite_skewed(x - item_width / 2, top, item_width, item_height, sprite, item.mask, 0, 0, false);
        }
        for (x, y, health) in overhead.health {
            self.surface.draw_box_alpha(x - 15, y - 3, health, 5, 0xff00, 192);
            self.surface.draw_box_alpha(x - 15 + health, y - 3, 30 - health, 5, 0xff0000, 192);
        }
    }
}
