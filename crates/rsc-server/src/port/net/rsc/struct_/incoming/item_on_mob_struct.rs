// Translated from com.openrsc.server.net.rsc.struct.incoming.ItemOnMobStruct by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub ItemOnMobStruct(ItemOnMobStructFields): AbstractStruct, "com.openrsc.server.net.rsc.struct.incoming.ItemOnMobStruct" [] {
        server_index: i32,
        slot_index: i32,
    }
    methods {
    }
}

impl ItemOnMobStruct {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractStruct::init(self);
    }
}
