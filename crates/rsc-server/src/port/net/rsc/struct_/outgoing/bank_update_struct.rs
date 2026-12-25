// Translated from com.openrsc.server.net.rsc.struct.outgoing.BankUpdateStruct by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub BankUpdateStruct(BankUpdateStructFields): AbstractStruct, "com.openrsc.server.net.rsc.struct.outgoing.BankUpdateStruct" [] {
        slot: i32,
        catalog_id: i32,
        amount: i32,
    }
    methods {
    }
}

impl BankUpdateStruct {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractStruct::init(self);
    }
}
