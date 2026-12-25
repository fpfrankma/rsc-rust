// Translated from com.openrsc.server.net.rsc.struct.incoming.EquipStruct by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub EquipStruct(EquipStructFields): AbstractStruct, "com.openrsc.server.net.rsc.struct.incoming.EquipStruct" [] {
        slot_index: i32,
    }
    methods {
    }
}

impl EquipStruct {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractStruct::init(self);
    }
}
