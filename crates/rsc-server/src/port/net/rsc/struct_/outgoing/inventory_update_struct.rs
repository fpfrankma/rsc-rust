// Translated from com.openrsc.server.net.rsc.struct.outgoing.InventoryUpdateStruct by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub InventoryUpdateStruct(InventoryUpdateStructFields): AbstractStruct, "com.openrsc.server.net.rsc.struct.outgoing.InventoryUpdateStruct" [] {
        slot: i32,
        wielded: i32,
        catalog_id: i32,
        noted: i32,
        amount: i32,
    }
    methods {
    }
}

impl InventoryUpdateStruct {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractStruct::init(self);
    }
}
