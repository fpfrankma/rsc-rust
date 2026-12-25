//! The bank.

use super::{Game, Stack, WIDTH};
use rsc_proto::{opcode::ClientOp, packet::Writer};

const LEFT: i32 = WIDTH / 2 - 204;
const PAGE: usize = 48;

/// Every amount on offer, where it is written, and which part of the row belongs to it.
const AMOUNTS: [(i32, &str, i32, i32, i32); 6] = [
    (1, "One", 222, 220, 250), (5, "Five", 252, 250, 280), (25, "25", 282, 280, 305), (100, "100", 307, 305, 335),
    (500, "500", 337, 335, 368), (2500, "2500", 370, 370, 400),
];

pub struct Bank {
    pub open: bool,
    pub limit: usize,
    pub stored: Vec<Stack>,
    /// What is stored, then what the player carries and could store.
    shown: Vec<Stack>,
    page: usize,
    selected: Option<(usize, usize)>,
}

impl Default for Bank {
    fn default() -> Self {
        Self { open: false, limit: 48, stored: Vec::new(), shown: Vec::new(), page: 0, selected: None }
    }
}

impl Game {
    pub(super) fn merge_bank(&mut self) {
        let bank = &mut self.bank;
        bank.stored.retain(|stack| stack.id < self.defs.items.len());
        bank.shown.clone_from(&bank.stored);
        for held in self.inventory.iter() {
            if bank.shown.len() >= bank.limit {
                break;
            }
            if bank.shown.iter().all(|stack| stack.id != held.id) {
                bank.shown.push(Stack { id: held.id, count: 0 });
            }
        }
    }

    /// How many of the selected item can be taken out and put in.
    fn bank_amounts(&self) -> Option<(usize, i32, i32)> {
        let Stack { id, count } = self.bank.shown[self.bank.selected?.0];
        let stored = if self.defs.items[id].stackable == 1 { count.min(1) } else { count };
        Some((id, stored, self.count_held(id)))
    }

    fn click_bank(&mut self) {
        let (x, y) = (self.input.x - LEFT, self.input.y);
        let count = self.bank.shown.len();
        if (0..408).contains(&x) && (12..280).contains(&y) {
            for slot in 0..PAGE {
                let (left, top) = (7 + slot as i32 % 8 * 49, 28 + slot as i32 / 8 * 34);
                let slot = self.bank.page * PAGE + slot;
                if (left + 1..left + 49).contains(&x) && (top + 1..top + 34).contains(&y)
                    && let Some(stack) = self.bank.shown.get(slot)
                {
                    self.bank.selected = Some((slot, stack.id));
                }
            }
            let Some((id, stored, held)) = self.bank_amounts() else { return };
            // The original looks for clicks three pixels below where it draws the amounts.
            let rows = [(ClientOp::BankWithdraw, 241, stored, 0x1234_5678), (ClientOp::BankDeposit, 266, held, -0x789a_bcdf)];
            for (op, top, available, check) in rows {
                for (amount, _, _, left, right) in AMOUNTS {
                    if available >= amount && (left..right).contains(&x) && (top..top + 12).contains(&y) {
                        let mut w = Writer::new();
                        w.u16(id as i32).u16(amount).i32(check);
                        self.send(op, &w);
                    }
                }
            }
            return;
        }
        let pages = [(50..=115, 0, PAGE), (115..=180, 1, PAGE), (180..=245, 2, PAGE * 2), (245..=310, 3, PAGE * 3)];
        let page = pages.into_iter().find(|(across, _, over)| y <= 12 && count > *over && across.contains(&x));
        if let Some((_, page, _)) = page {
            self.bank.page = page;
        } else {
            self.bank.open = false;
            self.send(ClientOp::BankClose, &Writer::new());
        }
    }

    pub(super) fn draw_bank(&mut self) {
        let count = self.bank.shown.len();
        self.bank.page = self.bank.page.min(count.saturating_sub(1) / PAGE);
        let still_there = |(slot, id): &(usize, usize)| self.bank.shown.get(*slot).is_some_and(|stack| stack.id == *id);
        self.bank.selected = self.bank.selected.filter(still_there);
        if self.click != 0 {
            self.click = 0;
            self.click_bank();
            if !self.bank.open {
                return;
            }
        }
        let s = &mut self.surface;
        s.draw_box(LEFT, 0, 408, 12, 192);
        s.draw_box_alpha(LEFT, 12, 408, 17, 0x989898, 160);
        s.draw_box_alpha(LEFT, 29, 8, 204, 0x989898, 160);
        s.draw_box_alpha(LEFT + 399, 29, 9, 204, 0x989898, 160);
        s.draw_box_alpha(LEFT, 233, 408, 47, 0x989898, 160);
        s.draw_string("Bank", LEFT + 1, 10, 1, 0xffffff);
        for page in 0..4 {
            if count <= page.max(1) * PAGE {
                break;
            }
            let left = LEFT + 50 + page as i32 * 65;
            let colour = if self.bank.page == page {
                0xff0000
            } else if self.over(left + 1..left + 65, 0..12) {
                0xffff00
            } else {
                0xffffff
            };
            self.surface.draw_string(&format!("<page {}>", page + 1), left, 10, 1, colour);
        }
        let colour = if self.over(LEFT + 321..LEFT + 408, 0..12) { 0xff0000 } else { 0xffffff };
        self.surface.draw_string_right("Close window", LEFT + 406, 10, 1, colour);
        self.surface.draw_string("Number in bank in green", LEFT + 7, 24, 1, 0xff00);
        self.surface.draw_string("Number held in blue", LEFT + 289, 24, 1, 0xffff);
        for i in 0..PAGE {
            let slot = self.bank.page * PAGE + i;
            let (x, y) = (LEFT + 7 + i as i32 % 8 * 49, 28 + i as i32 / 8 * 34);
            let selected = self.bank.selected.is_some_and(|(at, _)| at == slot);
            self.surface.draw_box_alpha(x, y, 49, 34, if selected { 0xff0000 } else { 0xd0d0d0 }, 160);
            self.surface.draw_box_edge(x, y, 50, 35, 0);
            if let Some(&Stack { id, count }) = self.bank.shown.get(slot) {
                self.draw_item(x, y, id);
                let held = self.count_held(id).to_string();
                self.surface.draw_string(&count.to_string(), x + 1, y + 10, 1, 0xff00);
                self.surface.draw_string_right(&held, x + 47, y + 29, 1, 0xffff);
            }
        }
        self.surface.draw_line_horizontal(LEFT + 5, 256, 398, 0);
        let Some((id, stored, held)) = self.bank_amounts() else {
            let text = "Select an object to withdraw or deposit";
            self.surface.draw_string_centre(text, LEFT + 204, 248, 3, 0xffff00);
            return;
        };
        for (verb, y, available) in [("Withdraw", 248, stored), ("Deposit", 273, held)] {
            if available <= 0 {
                continue;
            }
            let text = format!("{verb} {}", self.defs.items[id].name);
            self.surface.draw_string(&text, LEFT + 2, y, 1, 0xffffff);
            for (amount, label, x, left, right) in AMOUNTS {
                if available >= amount {
                    let over = self.over(LEFT + left..LEFT + right, y - 10..y + 2);
                    self.surface.draw_string(label, LEFT + x, y, 1, if over { 0xff0000 } else { 0xffffff });
                }
            }
        }
    }
}
