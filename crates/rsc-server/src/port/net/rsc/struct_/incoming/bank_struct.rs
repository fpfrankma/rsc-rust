// Translated from com.openrsc.server.net.rsc.struct.incoming.BankStruct by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub IncomingBankStruct(IncomingBankStructFields): AbstractStruct, "com.openrsc.server.net.rsc.struct.incoming.BankStruct" [] {
        catalog_id: i32,
        amount: i32,
        magic_number: i32,
        preset_slot: i32,
    }
    methods {
    }
}

impl IncomingBankStruct {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractStruct::init(self);
    }
}
