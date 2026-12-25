// Translated from com.openrsc.server.net.rsc.struct.incoming.ChatStruct by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub ChatStruct(ChatStructFields): AbstractStruct, "com.openrsc.server.net.rsc.struct.incoming.ChatStruct" [] {
        message: Str,
    }
    methods {
    }
}

impl ChatStruct {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractStruct::init(self);
    }
}
