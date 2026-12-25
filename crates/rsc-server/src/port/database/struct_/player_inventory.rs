// Translated from com.openrsc.server.database.struct.PlayerInventory by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub PlayerInventory(PlayerInventoryFields): Obj, "com.openrsc.server.database.struct.PlayerInventory" [] {
        item_id: i64,
        wielded: bool,
        slot: i32,
        item: Item,
        amount: i32,
        noted: bool,
        catalog_id: i32,
        durability: i32,
    }
    methods {
    }
}

impl PlayerInventory {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
}
