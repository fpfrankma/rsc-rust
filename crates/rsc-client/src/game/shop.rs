//! Shops.

use super::{Game, ITEMS};
use rsc_proto::{opcode::ClientOp, packet::{Reader, Writer}};
use std::error::Error;

const LEFT: i32 = 52;
const TOP: i32 = 44;
pub(super) const COINS: usize = 10;

#[derive(Debug, Clone, Copy)]
struct Stock {
    item: usize,
    count: i32,
    /// Added to the shop's own percentage of the base price.
    percent: i32,
}

pub struct Shop {
    pub open: bool,
    slots: [Option<Stock>; 40],
    sells_at: i32,
    buys_at: i32,
    selected: Option<(usize, usize)>,
}

impl Default for Shop {
    fn default() -> Self {
        Self { open: false, slots: [None; 40], sells_at: 0, buys_at: 0, selected: None }
    }
}

impl Game {
    pub(super) fn open_shop(&mut self, r: &mut Reader) -> Result<(), Box<dyn Error>> {
        self.shop.open = true;
        let (count, general) = (r.u8()? as usize, r.u8()? == 1);
        // The names in the original are from the player's side.
        (self.shop.buys_at, self.shop.sells_at) = (r.u8()?, r.u8()?);
        self.shop.slots = [None; 40];
        for slot in 0..count {
            let stock = Stock { item: r.u16()? as usize, count: r.u16()?, percent: r.i8()? };
            if stock.item >= self.defs.items.len() {
                return Err("no such item".into());
            }
            *self.shop.slots.get_mut(slot).ok_or("the shop is too big")? = Some(stock);
        }
        if general {
            // Anything can be sold here, so the player's own items fill the last slots.
            let mut slot = 39;
            for held in self.inventory.iter() {
                if slot < count {
                    break;
                }
                let listed = self.shop.slots.iter().flatten().any(|stock| stock.item == held.id);
                if !listed && held.id != COINS {
                    self.shop.slots[slot] = Some(Stock { item: held.id, count: 0, percent: 0 });
                    slot -= 1;
                }
            }
        }
        let still_there = |(slot, item): &(usize, usize)| self.shop.slots[*slot].is_some_and(|stock| stock.item == *item);
        self.shop.selected = self.shop.selected.filter(still_there);
        Ok(())
    }

    fn price(&self, stock: Stock, percent: i32) -> i32 {
        (percent + stock.percent).max(10).wrapping_mul(self.defs.items[stock.item].base_price) / 100
    }

    fn click_shop(&mut self) {
        let (x, y) = (self.input.x - LEFT, self.input.y - TOP);
        if !(0..408).contains(&x) || !(12..246).contains(&y) {
            self.send(ClientOp::ShopClose, &Writer::new());
            self.shop.open = false;
            return;
        }
        for slot in 0..40 {
            let (left, top) = (7 + slot as i32 % 8 * 49, 28 + slot as i32 / 8 * 34);
            if (left + 1..left + 49).contains(&x) && (top + 1..top + 34).contains(&y)
                && let Some(stock) = self.shop.slots[slot]
            {
                self.shop.selected = Some((slot, stock.item));
            }
        }
        let Some(stock) = self.shop.selected.and_then(|(slot, _)| self.shop.slots[slot]) else { return };
        if stock.count > 0 && (299..408).contains(&x) && (204..=215).contains(&y) {
            let mut w = Writer::new();
            w.u16(stock.item as i32).i32(self.price(stock, self.shop.sells_at));
            self.send(ClientOp::ShopBuy, &w);
        }
        if (3..112).contains(&x) && (229..=240).contains(&y) && self.count_held(stock.item) > 0 {
            let mut w = Writer::new();
            w.u16(stock.item as i32).i32(self.price(stock, self.shop.buys_at));
            self.send(ClientOp::ShopSell, &w);
        }
    }

    pub(super) fn draw_shop(&mut self) {
        if self.click != 0 {
            self.click = 0;
            self.click_shop();
            if !self.shop.open {
                return;
            }
        }
        let red_over = |over: bool| if over { 0xff0000 } else { 0xffffff };
        let close = red_over(self.over(LEFT + 321..LEFT + 408, TOP..TOP + 12));
        let money = format!("Your money: {}gp", self.count_held(COINS));
        let s = &mut self.surface;
        s.draw_box(LEFT, TOP, 408, 12, 192);
        s.draw_box_alpha(LEFT, TOP + 12, 408, 17, 0x989898, 160);
        s.draw_box_alpha(LEFT, TOP + 29, 8, 170, 0x989898, 160);
        s.draw_box_alpha(LEFT + 399, TOP + 29, 9, 170, 0x989898, 160);
        s.draw_box_alpha(LEFT, TOP + 199, 408, 47, 0x989898, 160);
        s.draw_string("Buying and selling items", LEFT + 1, TOP + 10, 1, 0xffffff);
        s.draw_string_right("Close window", LEFT + 406, TOP + 10, 1, close);
        s.draw_string("Shops stock in green", LEFT + 2, TOP + 24, 1, 0xff00);
        s.draw_string("Number you own in blue", LEFT + 135, TOP + 24, 1, 0xffff);
        s.draw_string(&money, LEFT + 280, TOP + 24, 1, 0xffff00);
        let selected = self.shop.selected.map(|(slot, _)| slot);
        for slot in 0..40 {
            let (x, y) = (LEFT + 7 + slot as i32 % 8 * 49, TOP + 28 + slot as i32 / 8 * 34);
            let colour = if selected == Some(slot) { 0xff0000 } else { 0xd0d0d0 };
            self.surface.draw_box_alpha(x, y, 49, 34, colour, 160);
            self.surface.draw_box_edge(x, y, 50, 35, 0);
            if let Some(stock) = self.shop.slots[slot] {
                self.draw_item(x, y, stock.item);
                let held = self.count_held(stock.item).to_string();
                self.surface.draw_string(&stock.count.to_string(), x + 1, y + 10, 1, 0xff00);
                self.surface.draw_string_right(&held, x + 47, y + 10, 1, 0xffff);
            }
        }
        self.surface.draw_line_horizontal(LEFT + 5, TOP + 222, 398, 0);
        let Some(slot) = selected else {
            self.surface.draw_string_centre("Select an object to buy or sell", LEFT + 204, TOP + 214, 3, 0xffff00);
            return;
        };
        let Some(stock) = self.shop.slots[slot] else { return };
        let name = &self.defs.items[stock.item].name;
        if stock.count > 0 {
            let offer = format!("Buy a new {name} for {}gp", self.price(stock, self.shop.sells_at));
            let colour = red_over(self.over(LEFT + 299..LEFT + 408, TOP + 204..TOP + 216));
            self.surface.draw_string(&offer, LEFT + 2, TOP + 214, 1, 0xffff00);
            self.surface.draw_string_right("Click here to buy", LEFT + 405, TOP + 214, 3, colour);
        } else {
            let text = "This item is not currently available to buy";
            self.surface.draw_string_centre(text, LEFT + 204, TOP + 214, 3, 0xffff00);
        }
        if self.count_held(stock.item) > 0 {
            let offer = format!("Sell your {name} for {}gp", self.price(stock, self.shop.buys_at));
            let colour = red_over(self.over(LEFT + 3..LEFT + 112, TOP + 229..TOP + 241));
            self.surface.draw_string_right(&offer, LEFT + 405, TOP + 239, 1, 0xffff00);
            self.surface.draw_string("Click here to sell", LEFT + 2, TOP + 239, 3, colour);
        } else {
            let text = "You do not have any of this item to sell";
            self.surface.draw_string_centre(text, LEFT + 204, TOP + 239, 3, 0xffff00);
        }
    }

    /// Draws an item in its colour at the size used everywhere but on the ground.
    pub(super) fn draw_item(&mut self, x: i32, y: i32, id: usize) {
        let item = &self.defs.items[id];
        self.surface.draw_sprite_skewed(x, y, 48, 32, ITEMS + item.sprite as usize, item.mask, 0, 0, false);
    }
}
