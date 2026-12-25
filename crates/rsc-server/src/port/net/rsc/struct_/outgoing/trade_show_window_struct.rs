// Translated from com.openrsc.server.net.rsc.struct.outgoing.TradeShowWindowStruct by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub TradeShowWindowStruct(TradeShowWindowStructFields): AbstractStruct, "com.openrsc.server.net.rsc.struct.outgoing.TradeShowWindowStruct" [] {
        server_index: i32,
    }
    methods {
    }
}

impl TradeShowWindowStruct {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractStruct::init(self);
    }
}
