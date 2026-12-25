// Translated from com.openrsc.server.net.rsc.struct.incoming.ItemOnGroundItemStruct by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub ItemOnGroundItemStruct(ItemOnGroundItemStructFields): AbstractStruct, "com.openrsc.server.net.rsc.struct.incoming.ItemOnGroundItemStruct" [] {
        ground_item_coord: Point,
        slot_index: i32,
        ground_item_id: i32,
    }
    methods {
    }
}

impl ItemOnGroundItemStruct {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractStruct::init(self);
    }
}
