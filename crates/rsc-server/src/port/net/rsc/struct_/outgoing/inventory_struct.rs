// Translated from com.openrsc.server.net.rsc.struct.outgoing.InventoryStruct by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub InventoryStruct(InventoryStructFields): AbstractStruct, "com.openrsc.server.net.rsc.struct.outgoing.InventoryStruct" [] {
        inventory_size: i32,
        wielded: Array<i32>,
        catalog_i_ds: Array<i32>,
        noted: Array<i32>,
        amount: Array<i32>,
    }
    methods {
    }
}

impl InventoryStruct {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractStruct::init(self);
    }
}
