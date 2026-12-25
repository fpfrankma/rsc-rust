// Translated from com.openrsc.server.net.rsc.struct.incoming.NoPayloadStruct by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub IncomingNoPayloadStruct(IncomingNoPayloadStructFields): AbstractStruct, "com.openrsc.server.net.rsc.struct.incoming.NoPayloadStruct" [] {
    }
    methods {
    }
}

impl IncomingNoPayloadStruct {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractStruct::init(self);
    }
}
