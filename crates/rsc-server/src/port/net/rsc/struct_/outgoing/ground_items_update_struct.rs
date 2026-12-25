// Translated from com.openrsc.server.net.rsc.struct.outgoing.GroundItemsUpdateStruct by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub GroundItemsUpdateStruct(GroundItemsUpdateStructFields): AbstractStruct, "com.openrsc.server.net.rsc.struct.outgoing.GroundItemsUpdateStruct" [] {
        objects: List<ItemLoc>,
    }
    methods {
    }
}

impl GroundItemsUpdateStruct {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractStruct::init(self);
    }
}
