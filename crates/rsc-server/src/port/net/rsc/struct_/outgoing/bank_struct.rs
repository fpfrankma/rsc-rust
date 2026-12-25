// Translated from com.openrsc.server.net.rsc.struct.outgoing.BankStruct by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub OutgoingBankStruct(OutgoingBankStructFields): AbstractStruct, "com.openrsc.server.net.rsc.struct.outgoing.BankStruct" [] {
        items_stored_size: i32,
        max_bank_size: i32,
        catalog_i_ds: Array<i32>,
        amount: Array<i32>,
    }
    methods {
    }
}

impl OutgoingBankStruct {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractStruct::init(self);
    }
}
