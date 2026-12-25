// Translated from com.openrsc.server.model.container.ItemStatus by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub ItemStatus(ItemStatusFields): Obj, "com.openrsc.server.model.container.ItemStatus" [] {
        catalog_id: i32,
        amount: i32,
        noted: bool,
        wielded: bool,
        durability: i32,
    }
    methods {
    }
}

impl ItemStatus {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        self.f().catalog_id.set(-1);
        self.f().amount.set(0);
        self.f().noted.set(false);
        self.f().wielded.set(false);
        self.f().durability.set(100);
    }
    pub fn get_catalog_id(&self) -> i32 {
        return self.f().catalog_id.get();
    }
    pub fn set_catalog_id(&self, catalog_id: i32) {
        self.f().catalog_id.set(catalog_id);
    }
    pub fn get_amount(&self) -> i32 {
        return self.f().amount.get();
    }
    pub fn set_amount(&self, amount: i32) {
        let mut amount = amount;
        if amount < 0 {
            amount = 0;
        }
        self.f().amount.set(amount);
    }
    pub fn get_noted(&self) -> bool {
        return self.f().noted.get();
    }
    pub fn set_noted(&self, noted: bool) {
        self.f().noted.set(noted);
    }
    pub fn is_wielded(&self) -> bool {
        return self.f().wielded.get();
    }
    pub fn set_wielded(&self, wielded: bool) {
        self.f().wielded.set(wielded);
    }
    pub fn get_durability(&self) -> i32 {
        return self.f().durability.get();
    }
    pub fn set_durability(&self, durability: i32) {
        let mut durability = durability;
        if durability < 0 {
            durability = 0;
        } else if durability > 100 {
            durability = 100;
        }
        self.f().durability.set(durability);
    }
}
