// Translated from com.openrsc.server.plugins.authentic.skills.thieving.LootItem by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub LootItem(LootItemFields): Obj, "com.openrsc.server.plugins.authentic.skills.thieving.LootItem" [] {
        id: i32,
        amount: i32,
        chance: i32,
    }
    methods {
        COMPARE_TO: fn(&Obj, &Obj) -> i32 = |this, other| LootItem::of(this).compare_to(LootItem::of(other));
    }
}

impl LootItem {
    pub fn new(id: i32, amount: i32, chance: i32) -> Self {
        let this = Self::create();
        this.init(id, amount, chance);
        this
    }
    pub fn init(&self, id: i32, amount: i32, chance: i32) {
        self.f().id.set(id);
        self.f().amount.set(amount);
        self.f().chance.set(chance);
    }
    pub fn get_chance(&self) -> i32 {
        return self.f().chance.get();
    }
    pub fn compare_to(&self, arg0: &LootItem) -> i32 {
        if self.get_chance() > arg0.get_chance() {
            return 1;
        } else {
            return -1;
        }
        unreachable!()
    }
    pub fn get_amount(&self) -> i32 {
        return self.f().amount.get();
    }
    pub fn get_id(&self) -> i32 {
        return self.f().id.get();
    }
}
