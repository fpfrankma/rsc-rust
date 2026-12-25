// Translated from com.openrsc.server.external.ItemLoc by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub ItemLoc(ItemLocFields): Obj, "com.openrsc.server.external.ItemLoc" [] {
        noted: i32,
        amount: i32,
        id: i32,
        respawn_time: i32,
        x: i32,
        y: i32,
    }
    methods {
    }
}

impl ItemLoc {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn new_6(id: i32, x: i32, y: i32, amount: i32, respawn_time: i32, noted: i32) -> Self {
        let this = Self::create();
        this.init_6(id, x, y, amount, respawn_time, noted);
        this
    }
    pub fn init_6(&self, id: i32, x: i32, y: i32, amount: i32, respawn_time: i32, noted: i32) {
        self.f().id.set(id);
        self.f().x.set(x);
        self.f().y.set(y);
        self.f().amount.set(amount);
        self.f().respawn_time.set(respawn_time);
        self.f().noted.set(noted);
    }
    pub fn get_id(&self) -> i32 {
        return self.f().id.get();
    }
    pub fn get_respawn_time(&self) -> i32 {
        return self.f().respawn_time.get();
    }
    pub fn get_x(&self) -> i32 {
        return self.f().x.get();
    }
    pub fn get_y(&self) -> i32 {
        return self.f().y.get();
    }
}
