// Translated from com.openrsc.server.net.rsc.struct.outgoing.DuelAcceptStruct by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub DuelAcceptStruct(DuelAcceptStructFields): AbstractStruct, "com.openrsc.server.net.rsc.struct.outgoing.DuelAcceptStruct" [] {
        accepted: i32,
    }
    methods {
    }
}

impl DuelAcceptStruct {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractStruct::init(self);
    }
}
