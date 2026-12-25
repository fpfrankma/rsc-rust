// Translated from com.openrsc.server.net.rsc.struct.incoming.ItemOnItemStruct by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub ItemOnItemStruct(ItemOnItemStructFields): AbstractStruct, "com.openrsc.server.net.rsc.struct.incoming.ItemOnItemStruct" [] {
        slot_index1: i32,
        slot_index2: i32,
    }
    methods {
    }
}

impl ItemOnItemStruct {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractStruct::init(self);
    }
}
