// Translated from com.openrsc.server.net.rsc.struct.outgoing.TradeAcceptStruct by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub TradeAcceptStruct(TradeAcceptStructFields): AbstractStruct, "com.openrsc.server.net.rsc.struct.outgoing.TradeAcceptStruct" [] {
        accepted: i32,
    }
    methods {
    }
}

impl TradeAcceptStruct {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractStruct::init(self);
    }
}
