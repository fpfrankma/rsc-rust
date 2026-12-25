// Translated from com.openrsc.server.net.rsc.struct.outgoing.DuelShowWindowStruct by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub DuelShowWindowStruct(DuelShowWindowStructFields): AbstractStruct, "com.openrsc.server.net.rsc.struct.outgoing.DuelShowWindowStruct" [] {
        server_index: i32,
    }
    methods {
    }
}

impl DuelShowWindowStruct {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractStruct::init(self);
    }
}
