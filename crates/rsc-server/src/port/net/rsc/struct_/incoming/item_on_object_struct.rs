// Translated from com.openrsc.server.net.rsc.struct.incoming.ItemOnObjectStruct by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub ItemOnObjectStruct(ItemOnObjectStructFields): AbstractStruct, "com.openrsc.server.net.rsc.struct.incoming.ItemOnObjectStruct" [] {
        coord_object: Point,
        direction: i32,
        slot_id: i32,
    }
    methods {
    }
}

impl ItemOnObjectStruct {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractStruct::init(self);
        self.f().direction.set(0);
    }
}
