// Translated from com.openrsc.server.net.rsc.struct.outgoing.NoPayloadStruct by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub OutgoingNoPayloadStruct(OutgoingNoPayloadStructFields): AbstractStruct, "com.openrsc.server.net.rsc.struct.outgoing.NoPayloadStruct" [] {
    }
    methods {
    }
}

impl OutgoingNoPayloadStruct {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractStruct::init(self);
    }
}
