// Translated from com.openrsc.server.model.Shop by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Shop(ShopFields): Obj, "com.openrsc.server.model.Shop" [] {
        general: bool,
        respawn_rate: i32,
        buy_modifier: i32,
        sell_modifier: i32,
        price_modifier: i32,
        items: Array<Item>,
        shop_items: List<Item>,
        players: List<Player>,
        area: Str,
        owner_i_ds: Array<i32>,
    }
    methods {
    }
}

impl Shop {
    pub fn new_6(general: bool, respawn_rate: i32, buy_modifier: i32, sell_modifier: i32, price_modifier: i32, items: &Array<Item>) -> Self {
        let this = Self::create();
        this.init_6(general, respawn_rate, buy_modifier, sell_modifier, price_modifier, items);
        this
    }
    pub fn init_6(&self, general: bool, respawn_rate: i32, buy_modifier: i32, sell_modifier: i32, price_modifier: i32, items: &Array<Item>) {
        self.f().shop_items.set(List::<Item>::new());
        self.f().players.set(List::<Player>::new());
        self.f().area.set(s("-null-"));
        self.f().owner_i_ds.set(null());
        self.f().general.set(general);
        self.f().respawn_rate.set(respawn_rate);
        self.f().buy_modifier.set(buy_modifier);
        self.f().sell_modifier.set(sell_modifier);
        self.f().price_modifier.set(price_modifier);
        self.f().items.set(items.clone());
        for item in items.each() {
            self.f().shop_items.get().add(&Item::new_int_int(item.get_catalog_id(), item.get_amount()));
        }
    }
    pub fn new(old_shop: &Shop, name: &Str, ids: &Array<i32>) -> Self {
        let this = Self::create();
        this.init(old_shop, name, ids);
        this
    }
    pub fn init(&self, old_shop: &Shop, name: &Str, ids: &Array<i32>) {
        self.f().shop_items.set(List::<Item>::new());
        self.f().players.set(List::<Player>::new());
        self.f().area.set(s("-null-"));
        self.f().owner_i_ds.set(null());
        self.f().general.set(old_shop.f().general.get());
        self.f().respawn_rate.set(old_shop.f().respawn_rate.get());
        self.f().buy_modifier.set(old_shop.f().buy_modifier.get());
        self.f().sell_modifier.set(old_shop.f().sell_modifier.get());
        self.f().price_modifier.set(old_shop.f().price_modifier.get());
        self.f().items.set(old_shop.f().items.get());
        self.f().area.set(name.clone());
        self.f().owner_i_ds.set(ids.clone());
        for item in self.f().items.get().each() {
            self.f().shop_items.get().add(&Item::new_int_int(item.get_catalog_id(), item.get_amount()));
        }
    }
    pub fn add_player(&self, player: &Player) -> bool {
        {
            if self.f().players.get().contains(player) {
                return false;
            }
            return self.f().players.get().add(player);
        }
        unreachable!()
    }
    pub fn remove_player(&self, player: &Player) {
        {
            if !self.f().players.get().contains(player) {
                return;
            }
            self.f().players.get().remove(player);
        }
    }
    pub fn restock(&self) {
        {
            let mut update_players: bool = false;
            {
                let mut i: i32 = 0;
                while i < self.f().shop_items.get().size() {
                    let shop_item: Item = self.f().shop_items.get().get(i);
                    let mut amount: i32 = shop_item.get_amount();
                    let delemitor: i32 = i - (self.f().items.get().len() - 1);
                    if delemitor <= 0 {
                        if amount < self.f().items.get().at(i).get_amount() {
                            shop_item.get_item_status().set_amount({ amount += 1; amount });
                            update_players = true;
                        } else if amount > self.f().items.get().at(i).get_amount() {
                            shop_item.get_item_status().set_amount({ amount -= 1; amount });
                            update_players = true;
                        }
                    } else {
                        shop_item.get_item_status().set_amount({ amount -= 1; amount });
                        if amount <= 0 {
                            self.f().shop_items.get().remove_at(i);
                        }
                        update_players = true;
                    }
                    i += 1;
                }
            }
            if update_players {
                self.update_players();
            }
        }
    }
    pub fn add_shop_item(&self, item: &Item) {
        let mut has: bool = false;
        {
            for i in self.f().shop_items.get().each() {
                if i.get_catalog_id() == item.get_catalog_id() {
                    let mut amount: i32 = i.get_amount() + item.get_amount();
                    if amount > (32767 as i32) * 2 - 1 {
                        amount = 65535;
                    }
                    i.get_item_status().set_amount(amount);
                    has = true;
                    break;
                }
            }
            if !has {
                self.f().shop_items.get().add(item);
            }
            self.update_players();
        }
    }
    pub fn remove_shop_item(&self, item: &Item) {
        {
            let shop_item: Iter<Item> = self.f().shop_items.get().iterator();
            while shop_item.has_next() {
                let i: Item = shop_item.next();
                if i.get_catalog_id() == item.get_catalog_id() {
                    if i.get_amount() - item.get_amount() <= 0 {
                        let mut original: bool = false;
                        {
                            for i2 in self.f().items.get().each() {
                                if i.get_catalog_id() == i2.get_catalog_id() {
                                    original = true;
                                    break;
                                }
                            }
                        }
                        if !original {
                            shop_item.remove_last();
                        } else {
                            i.get_item_status().set_amount(0);
                        }
                    } else {
                        i.get_item_status().set_amount(i.get_amount() - item.get_amount());
                    }
                }
            }
            self.update_players();
        }
    }
    pub fn update_players(&self) {
        {
            for player in self.f().players.get().each() {
                ActionSender::show_shop(&player, self);
            }
        }
    }
    pub fn current_stock(&self, item: &Item) -> i32 {
        return self.get_item_count(item.get_catalog_id());
    }
    pub fn can_hold_item(&self, item: &Item) -> bool {
        return 40 - self.f().shop_items.get().size() >= (if self.f().shop_items.get().contains(item) { 0 } else { 1 }) && self.current_stock(item) < (32767 as i32) - (-32768 as i32);
    }
    pub fn get_item_buy_price(&self, player: &Player, item_id: i32, default_price: i32, total_bought: i32) -> i32 {
        let world_uses_retro_prices: i32 = 0;
        let player_uses_retro_prices: i32 = 1;
        let combined_flag: i32 = (world_uses_retro_prices << 1) + player_uses_retro_prices;
        let mut desired_price: i32 = 0;
        let mut effective_price: i32 = 0;
        desired_price = { let given: i32 = 0; effective_price = given.clone(); given };
        match combined_flag {
            3 => {
                effective_price = { let given: i32 = self.calc_item_buy_price(item_id, default_price, total_bought, true); desired_price = given.clone(); given };
            }
            0 => {
                effective_price = { let given: i32 = self.calc_item_buy_price(item_id, default_price, total_bought, false); desired_price = given.clone(); given };
            }
            2 => {
                effective_price = self.calc_item_buy_price(item_id, default_price, total_bought, true);
                desired_price = self.calc_item_buy_price(item_id, default_price, total_bought, false);
            }
            1 => {
                effective_price = self.calc_item_buy_price(item_id, default_price, total_bought, false);
                desired_price = self.calc_item_buy_price(item_id, default_price, total_bought, true);
            }
            _ => {}
        }
        if effective_price != desired_price {
            throw(Throwable::with("PriceMismatchException", &s("A difference in shop prices encountered"), [desired_price, effective_price]));
        }
        return effective_price;
    }
    pub fn calc_item_buy_price(&self, item_id: i32, default_price: i32, total_bought: i32, retro_calc: bool) -> i32 {
        let mut buy_offset: i32 = 0;
        if retro_calc {
            buy_offset = self.get_retro_stock_offset(item_id);
        } else {
            buy_offset = self.get_stock_buy_offset(item_id, total_bought);
        }
        let mut price_mod: i32 = self.f().buy_modifier.get() + buy_offset;
        if price_mod < 10 {
            price_mod = 10;
        }
        return price_mod * default_price / 100;
    }
    pub fn get_item_sell_price(&self, player: &Player, item_id: i32, default_price: i32, total_removed: i32) -> i32 {
        let world_uses_retro_prices: i32 = 0;
        let player_uses_retro_prices: i32 = 1;
        let combined_flag: i32 = (world_uses_retro_prices << 1) + player_uses_retro_prices;
        let mut desired_price: i32 = 0;
        let mut effective_price: i32 = 0;
        desired_price = { let given: i32 = 0; effective_price = given.clone(); given };
        match combined_flag {
            3 => {
                effective_price = { let given: i32 = self.calc_item_sell_price(item_id, default_price, total_removed, true); desired_price = given.clone(); given };
            }
            0 => {
                effective_price = { let given: i32 = self.calc_item_sell_price(item_id, default_price, total_removed, false); desired_price = given.clone(); given };
            }
            2 => {
                effective_price = self.calc_item_sell_price(item_id, default_price, total_removed, true);
                desired_price = self.calc_item_sell_price(item_id, default_price, total_removed, false);
            }
            1 => {
                effective_price = self.calc_item_sell_price(item_id, default_price, total_removed, false);
                desired_price = self.calc_item_sell_price(item_id, default_price, total_removed, true);
            }
            _ => {}
        }
        if effective_price != desired_price {
            throw(Throwable::with("PriceMismatchException", &s("A difference in shop prices encountered"), [desired_price, effective_price]));
        }
        return effective_price;
    }
    pub fn calc_item_sell_price(&self, item_id: i32, default_price: i32, total_removed: i32, retro_calc: bool) -> i32 {
        let mut sell_offset: i32 = 0;
        if retro_calc {
            sell_offset = self.get_retro_stock_offset(item_id);
        } else {
            sell_offset = self.get_stock_offset(item_id, total_removed);
        }
        let mut price_mod: i32 = self.f().sell_modifier.get() + sell_offset;
        if price_mod < 10 {
            price_mod = 10;
        }
        return price_mod * default_price / 100;
    }
    pub fn should_stock(&self, id: i32) -> bool {
        if self.f().general.get() {
            return true;
        }
        for item in self.f().items.get().each() {
            if item.get_catalog_id() == id {
                return true;
            }
        }
        return false;
    }
    pub fn get_shop_item(&self, index: i32) -> Item {
        return self.f().shop_items.get().get(index);
    }
    pub fn get_item_count(&self, id: i32) -> i32 {
        let mut count: i32 = 0;
        {
            for item in self.f().shop_items.get().each() {
                if item.get_catalog_id() == id {
                    count += item.get_amount();
                }
            }
        }
        return count;
    }
    pub fn get_shop_size(&self) -> i32 {
        return self.f().shop_items.get().size();
    }
    pub fn is_general(&self) -> bool {
        return self.f().general.get();
    }
    pub fn get_respawn_rate(&self) -> i32 {
        return self.f().respawn_rate.get();
    }
    pub fn get_buy_modifier(&self) -> i32 {
        return self.f().buy_modifier.get();
    }
    pub fn get_sell_modifier(&self) -> i32 {
        return self.f().sell_modifier.get();
    }
    pub fn get_price_modifier(&self) -> i32 {
        return self.f().price_modifier.get();
    }
    pub fn get_stock_offset(&self, item_id: i32, total_removed: i32) -> i32 {
        let mut base_stock: i32 = 1;
        for item in self.f().items.get().each() {
            if item.get_catalog_id() == item_id {
                base_stock = item.get_amount() + 1;
            }
        }
        let mut offset: i32 = self.f().price_modifier.get() * (base_stock - (self.get_item_count(item_id) + total_removed));
        if offset < -100 {
            offset = -100;
        } else if offset > 100 {
            offset = 100;
        }
        return offset;
    }
    pub fn get_stock_buy_offset(&self, item_id: i32, total_removed: i32) -> i32 {
        let mut base_stock: i32 = 0;
        for item in self.f().items.get().each() {
            if item.get_catalog_id() == item_id {
                base_stock = item.get_amount();
            }
        }
        let mut offset: i32 = self.f().price_modifier.get() * (base_stock - (self.get_item_count(item_id) - total_removed));
        if offset < -100 {
            offset = -100;
        } else if offset > 100 {
            offset = 100;
        }
        return offset;
    }
    pub fn get_retro_stock_offset(&self, item_id: i32) -> i32 {
        let amount: i32 = self.get_item_count(item_id);
        let base_amount: i32 = self.get_stock(item_id);
        return MathUtil::bounded_number(base_amount - amount, -127, 127);
    }
    pub fn get_stock(&self, item_id: i32) -> i32 {
        for item in self.f().items.get().each() {
            if item.get_catalog_id() == item_id {
                return item.get_amount();
            }
        }
        return 0;
    }
    pub fn get_filtered_size(&self, max_id: i32) -> i32 {
        if max_id <= ItemId::NOTHING.id() {
            return self.get_shop_size();
        } else {
            return self.f().shop_items.get().stream().filter(|i: &Item| i.get_catalog_id() <= max_id).count() as i32;
        }
        unreachable!()
    }
}
