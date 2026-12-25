// Translated from com.openrsc.server.net.rsc.struct.incoming.ItemCommandStruct by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub ItemCommandStruct(ItemCommandStructFields): AbstractStruct, "com.openrsc.server.net.rsc.struct.incoming.ItemCommandStruct" [] {
        index: i32,
        amount: i32,
    }
    methods {
    }
}

impl ItemCommandStruct {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractStruct::init(self);
        self.f().amount.set(1);
    }
}
