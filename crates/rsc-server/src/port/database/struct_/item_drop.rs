// Translated from com.openrsc.server.database.struct.ItemDrop by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub ItemDrop(ItemDropFields): Obj, "com.openrsc.server.database.struct.ItemDrop" [] {
        player_id: i32,
        npc_id: i32,
        item_id: i32,
        amount: i32,
    }
    methods {
    }
}

impl ItemDrop {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
}
