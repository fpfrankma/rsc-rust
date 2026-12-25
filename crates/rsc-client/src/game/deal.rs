//! Trading with and staking against another player. Both work the same way.

use super::{Game, HEIGHT, MEDIA, Message, Stack, WIDTH};
use crate::surface::Surface;
use rsc_proto::{opcode::ClientOp, packet::Writer};

const LEFT: i32 = WIDTH / 2 - 234;
const TOP: i32 = HEIGHT / 2 - 131;
const RULE_BOXES: [(i32, i32); 4] = [(93, 221), (93, 240), (191, 221), (191, 240)];

#[derive(Default)]
pub struct Deal {
    pub open: bool,
    pub partner: String,
    pub mine: Vec<Stack>,
    pub theirs: Vec<Stack>,
    pub accepted: bool,
    pub partner_accepted: bool,
    /// Duels only: no retreating, no magic, no prayer, no weapons.
    pub rules: [bool; 4],
    pub confirming: bool,
    pub confirm_partner: String,
    pub confirm_mine: Vec<Stack>,
    pub confirm_theirs: Vec<Stack>,
    pub confirm_rules: [bool; 4],
    pub confirmed: bool,
}

impl Deal {
    pub fn unaccept(&mut self) {
        (self.accepted, self.partner_accepted) = (false, false);
    }
}

/// Lines around the slots of both offers and the inventory.
fn draw_grids(s: &mut Surface, x: i32, y: i32, rows: i32, theirs: i32, height: i32) {
    for row in 0..rows {
        s.draw_line_horizontal(x + 8, y + 30 + row * 34, 197, 0);
        s.draw_line_horizontal(x + 8, y + theirs + row * 34, 197, 0);
    }
    for row in 0..7 {
        s.draw_line_horizontal(x + 216, y + 30 + row * 34, 246, 0);
    }
    for column in 0..6 {
        if column < 5 {
            s.draw_line_vertical(x + 8 + column * 49, y + 30, height, 0);
            s.draw_line_vertical(x + 8 + column * 49, y + theirs, height, 0);
        }
        s.draw_line_vertical(x + 216 + column * 49, y + 30, 205, 0);
    }
}

impl Game {
    fn deal(&mut self, duel: bool) -> &mut Deal {
        if duel { &mut self.duel } else { &mut self.trade }
    }

    fn send_offer(&mut self, duel: bool) {
        let deal = self.deal(duel);
        deal.unaccept();
        let mut w = Writer::new();
        w.u8(deal.mine.len() as i32);
        for stack in &deal.mine {
            w.u16(stack.id as i32).i32(stack.count);
        }
        self.send(if duel { ClientOp::DuelItemUpdate } else { ClientOp::TradeItemUpdate }, &w);
    }

    /// Puts an item from the inventory on the table, as often as the button was held.
    fn offer_item(&mut self, duel: bool, slot: usize, times: i32) {
        let Some(&held) = self.inventory.get(slot) else { return };
        let item = &self.defs.items[held.id];
        let (stacks, special) = (item.stackable == 0, item.special == 1);
        let owned = self.count_held(held.id);
        let deal = self.deal(duel);
        let (mut changed, mut offered) = (false, 0);
        for stack in deal.mine.iter_mut().filter(|stack| stack.id == held.id) {
            if stacks {
                stack.count = stack.count.max(held.count.min(stack.count.saturating_add(times)));
                changed = true;
            } else {
                offered += 1;
            }
        }
        changed |= owned <= offered;
        if special {
            let text = if duel { "This object cannot be added to a duel offer" } else { "This object cannot be traded with other players" };
            self.message(text, Message::Game);
            changed = true;
        }
        let deal = self.deal(duel);
        if !changed && deal.mine.len() < if duel { 8 } else { 12 } {
            deal.mine.push(Stack { id: held.id, count: 1 });
            changed = true;
        }
        if changed {
            self.send_offer(duel);
        }
    }

    fn take_back_item(&mut self, duel: bool, slot: usize, times: i32) {
        let Some(stack) = self.deal(duel).mine.get(slot).copied() else { return };
        let stacks = self.defs.items[stack.id].stackable == 0;
        if stacks && stack.count > times {
            self.deal(duel).mine[slot].count -= times;
        } else {
            self.deal(duel).mine.remove(slot);
            self.hold_time = 0;
        }
        self.send_offer(duel);
    }

    /// Draws item slots in rows, naming the one under the mouse at `label`.
    fn draw_stacks(&mut self, stacks: &[Stack], [left, top]: [i32; 2], columns: i32, label: Option<[i32; 2]>) {
        for (i, stack) in (0..).zip(stacks) {
            let (x, y) = (left + i % columns * 49, top + i / columns * 34);
            self.draw_item(x, y, stack.id);
            let item = &self.defs.items[stack.id];
            if item.stackable == 0 {
                self.surface.draw_string(&stack.count.to_string(), x + 1, y + 10, 1, 0xffff00);
            }
            if let Some([label_x, label_y]) = label.filter(|_| self.over(x + 1..x + 48, y + 1..y + 32)) {
                let text = format!("{}: @whi@{}", item.name, item.description);
                self.surface.draw_string(&text, label_x, label_y, 1, 0xffff00);
            }
        }
    }

    /// How often the button counts as clicked this frame. Holding it speeds up.
    fn take_clicks(&mut self) -> Option<i32> {
        let times = if self.repeat > 0 { self.repeat } else { i32::from(self.click != 0) };
        (times > 0).then_some(times)
    }

    fn click_deal(&mut self, duel: bool, times: i32) {
        let (accept, decline) = if duel {
            (ClientOp::DuelAccept, ClientOp::DuelDecline)
        } else {
            (ClientOp::TradeAccept, ClientOp::TradeDecline)
        };
        let (x, y) = (self.input.x - LEFT, self.input.y - TOP);
        if !(0..468).contains(&x) || !(0..262).contains(&y) {
            if self.click != 0 {
                self.deal(duel).open = false;
                self.send(decline, &Writer::new());
            }
            return;
        }
        if (217..462).contains(&x) && (31..235).contains(&y) {
            self.offer_item(duel, ((x - 217) / 49 + (y - 31) / 34 * 5) as usize, times);
        }
        if (9..205).contains(&x) && (31..if duel { 129 } else { 133 }).contains(&y) {
            self.take_back_item(duel, ((x - 9) / 49 + (y - 31) / 34 * 4) as usize, times);
        }
        if duel {
            let mut changed = false;
            for (rule, (left, top)) in self.duel.rules.iter_mut().zip(RULE_BOXES) {
                if (left..=left + 11).contains(&x) && (top..=top + 11).contains(&y) {
                    *rule = !*rule;
                    changed = true;
                }
            }
            if changed {
                let rules = self.duel.rules.map(i32::from);
                self.send_bytes(ClientOp::DuelSettings, &rules);
                self.duel.unaccept();
            }
        }
        if (217..=286).contains(&x) && (238..=259).contains(&y) {
            self.deal(duel).accepted = true;
            self.send(accept, &Writer::new());
        }
        if (394..463).contains(&x) && (238..259).contains(&y) {
            self.deal(duel).open = false;
            self.send(decline, &Writer::new());
        }
    }

    pub(super) fn draw_trade(&mut self) {
        if let Some(times) = self.take_clicks() {
            self.click_deal(false, times);
            (self.click, self.repeat) = (0, 0);
        }
        if !self.trade.open {
            return;
        }
        let (x, y) = (LEFT, TOP);
        let s = &mut self.surface;
        s.draw_box(x, y, 468, 12, 192);
        for (dx, dy, width, height, colour) in [
            (0, 12, 468, 18, 0x989898), (0, 30, 8, 248, 0x989898), (205, 30, 11, 248, 0x989898),
            (462, 30, 6, 248, 0x989898), (8, 133, 197, 22, 0x989898), (8, 258, 197, 20, 0x989898),
            (216, 235, 246, 43, 0x989898), (8, 30, 197, 103, 0xd0d0d0), (8, 155, 197, 103, 0xd0d0d0),
            (216, 30, 246, 205, 0xd0d0d0),
        ] {
            s.draw_box_alpha(x + dx, y + dy, width, height, colour, 160);
        }
        draw_grids(s, x, y, 4, 155, 103);
        s.draw_string(&format!("Trading with: {}", self.trade.partner), x + 1, y + 10, 1, 0xffffff);
        s.draw_string("Your Offer", x + 9, y + 27, 4, 0xffffff);
        s.draw_string("Opponent's Offer", x + 9, y + 152, 4, 0xffffff);
        s.draw_string("Your Inventory", x + 216, y + 27, 4, 0xffffff);
        self.draw_deal_buttons(false, x, y);
        self.draw_deal_items(false, x, y, 156);
    }

    fn draw_deal_items(&mut self, duel: bool, x: i32, y: i32, theirs_top: i32) {
        let deal = self.deal(duel);
        let (mine, theirs) = (deal.mine.clone(), deal.theirs.clone());
        let held: Vec<_> = self.inventory.iter().map(|slot| Stack { id: slot.id, count: slot.count }).collect();
        self.draw_stacks(&held, [x + 217, y + 31], 5, None);
        self.draw_stacks(&mine, [x + 9, y + 31], 4, Some([x + 8, y + 273]));
        self.draw_stacks(&theirs, [x + 9, y + theirs_top], 4, Some([x + 8, y + 273]));
    }

    pub(super) fn draw_duel(&mut self) {
        if let Some(times) = self.take_clicks() {
            self.click_deal(true, times);
            (self.click, self.repeat) = (0, 0);
        }
        if !self.duel.open {
            return;
        }
        // The original draws this window away from where it looks for clicks.
        let (x, y) = (LEFT + 22, TOP + 22);
        let s = &mut self.surface;
        s.draw_box(x, y, 468, 12, 0xc90b1d);
        for (dx, dy, width, height, colour) in [
            (0, 12, 468, 18, 0x989898), (0, 30, 8, 248, 0x989898), (205, 30, 11, 248, 0x989898),
            (462, 30, 6, 248, 0x989898), (8, 99, 197, 24, 0x989898), (8, 192, 197, 23, 0x989898),
            (8, 258, 197, 20, 0x989898), (216, 235, 246, 43, 0x989898), (8, 30, 197, 69, 0xd0d0d0),
            (8, 123, 197, 69, 0xd0d0d0), (8, 215, 197, 43, 0xd0d0d0), (216, 30, 246, 205, 0xd0d0d0),
        ] {
            s.draw_box_alpha(x + dx, y + dy, width, height, colour, 160);
        }
        draw_grids(s, x, y, 3, 123, 69);
        s.draw_line_horizontal(x + 8, y + 215, 197, 0);
        s.draw_line_horizontal(x + 8, y + 257, 197, 0);
        s.draw_line_vertical(x + 8, y + 215, 43, 0);
        s.draw_line_vertical(x + 204, y + 215, 43, 0);
        s.draw_string(&format!("Preparing to duel with: {}", self.duel.partner), x + 1, y + 10, 1, 0xffffff);
        s.draw_string("Your Stake", x + 9, y + 27, 4, 0xffffff);
        s.draw_string("Opponent's Stake", x + 9, y + 120, 4, 0xffffff);
        s.draw_string("Duel Options", x + 9, y + 212, 4, 0xffffff);
        s.draw_string("Your Inventory", x + 216, y + 27, 4, 0xffffff);
        let labels = [("No retreating", 9, 231), ("No magic", 9, 250), ("No prayer", 110, 231), ("No weapons", 110, 250)];
        for (label, dx, dy) in labels {
            s.draw_string(label, x + dx, y + dy, 3, 0xffff00);
        }
        for (rule, (dx, dy)) in self.duel.rules.into_iter().zip(RULE_BOXES) {
            s.draw_box_edge(x + dx, y + dy, 11, 11, 0xffff00);
            if rule {
                s.draw_box(x + dx + 2, y + dy + 2, 7, 7, 0xffff00);
            }
        }
        self.draw_deal_buttons(true, x, y);
        self.draw_deal_items(true, x, y, 124);
    }

    fn draw_deal_buttons(&mut self, duel: bool, x: i32, y: i32) {
        let deal = self.deal(duel);
        let (accepted, partner_accepted) = (deal.accepted, deal.partner_accepted);
        let s = &mut self.surface;
        if !accepted {
            s.draw_sprite(x + 217, y + 238, MEDIA + 25);
        }
        s.draw_sprite(x + 394, y + 238, MEDIA + 26);
        if partner_accepted {
            s.draw_string_centre("Other player", x + 341, y + 246, 1, 0xffffff);
            s.draw_string_centre("has accepted", x + 341, y + 256, 1, 0xffffff);
        }
        if accepted {
            s.draw_string_centre("Waiting for", x + 252, y + 246, 1, 0xffffff);
            s.draw_string_centre("other player", x + 252, y + 256, 1, 0xffffff);
        }
    }

    fn describe(&self, stack: Stack) -> String {
        let item = &self.defs.items[stack.id];
        if item.stackable == 0 { format!("{} x {}", item.name, super::amount(stack.count)) } else { item.name.clone() }
    }

    /// The last check before a trade or duel goes ahead.
    pub(super) fn draw_deal_confirm(&mut self, duel: bool) {
        let (x, y) = if duel { (LEFT + 22, TOP + 36) } else { (LEFT, TOP) };
        let deal = self.deal(duel);
        let title = format!("Please confirm your {} with @yel@{}", if duel { "duel" } else { "trade" }, deal.confirm_partner);
        let (mine, theirs) = (deal.confirm_mine.clone(), deal.confirm_theirs.clone());
        let (rules, confirmed) = (deal.confirm_rules, deal.confirmed);
        let (mine_title, theirs_title) =
            if duel { ("Your stake:", "Your opponent's stake:") } else { ("You are about to give:", "In return you will receive:") };
        self.surface.draw_box(x, y, 468, 16, 192);
        self.surface.draw_box_alpha(x, y + 16, 468, 246, 0x989898, 160);
        self.surface.draw_string_centre(&title, x + 234, y + 12, 1, 0xffffff);
        for (title, stacks, middle) in [(mine_title, mine, x + 117), (theirs_title, theirs, x + 351)] {
            self.surface.draw_string_centre(title, middle, y + 30, 1, 0xffff00);
            for (i, stack) in (0..).zip(&stacks) {
                let text = self.describe(*stack);
                self.surface.draw_string_centre(&text, middle, y + 42 + i * 12, 1, 0xffffff);
            }
            if stacks.is_empty() {
                self.surface.draw_string_centre("Nothing!", middle, y + 42, 1, 0xffffff);
            }
        }
        let s = &mut self.surface;
        if duel {
            let lines = [
                ("You can retreat from this duel", "No retreat is possible!"),
                ("Magic may be used", "Magic cannot be used"),
                ("Prayer may be used", "Prayer cannot be used"),
                ("Weapons may be used", "Weapons cannot be used"),
            ];
            for (i, (rule, (allowed, banned))) in (0..).zip(rules.into_iter().zip(lines)) {
                let (text, colour) = if rule { (banned, 0xff0000) } else { (allowed, 0xff00) };
                s.draw_string_centre(text, x + 234, y + 180 + i * 12, 1, colour);
            }
            s.draw_string_centre("If you are sure click 'Accept' to begin the duel", x + 234, y + 230, 1, 0xffffff);
        } else {
            s.draw_string_centre("Are you sure you want to do this?", x + 234, y + 200, 4, 0xffff);
            let warning = "There is NO WAY to reverse a trade if you change your mind.";
            s.draw_string_centre(warning, x + 234, y + 215, 1, 0xffffff);
            s.draw_string_centre("Remember that not all players are trustworthy", x + 234, y + 230, 1, 0xffffff);
        }
        if confirmed {
            s.draw_string_centre("Waiting for other player...", x + 234, y + 250, 1, 0xffff00);
        } else {
            s.draw_sprite(x + 118 - 35, y + 238, MEDIA + 25);
            s.draw_sprite(x + 352 - 35, y + 238, MEDIA + 26);
        }
        if self.click != 1 {
            return;
        }
        self.click = 0;
        if !self.over(x..x + 469, y..y + 263) {
            self.deal(duel).confirming = false;
            // The original declines a trade even when this is a duel.
            self.send(ClientOp::TradeDecline, &Writer::new());
        }
        if self.over(x + 83..x + 189, y + 238..y + 260) {
            self.deal(duel).confirmed = true;
            self.send(if duel { ClientOp::DuelConfirmAccept } else { ClientOp::TradeConfirmAccept }, &Writer::new());
        }
        if self.over(x + 317..x + 424, y + 238..y + 260) {
            self.deal(duel).confirming = false;
            self.send(if duel { ClientOp::DuelDecline } else { ClientOp::TradeDecline }, &Writer::new());
        }
    }
}
