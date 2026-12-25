// Translated from com.openrsc.server.database.struct.PlayerBank by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub PlayerBank(PlayerBankFields): Obj, "com.openrsc.server.database.struct.PlayerBank" [] {
        item_id: i64,
        item_status: ItemStatus,
    }
    methods {
    }
}

impl PlayerBank {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        self.f().item_status.set(ItemStatus::new());
    }
}
