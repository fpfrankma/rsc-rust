// Translated from com.openrsc.server.net.rsc.struct.outgoing.MessageBoxStruct by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub MessageBoxStruct(MessageBoxStructFields): AbstractStruct, "com.openrsc.server.net.rsc.struct.outgoing.MessageBoxStruct" [] {
        message: Str,
    }
    methods {
    }
}

impl MessageBoxStruct {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractStruct::init(self);
    }
}
