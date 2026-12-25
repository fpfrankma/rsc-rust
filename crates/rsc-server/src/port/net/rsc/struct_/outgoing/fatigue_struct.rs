// Translated from com.openrsc.server.net.rsc.struct.outgoing.FatigueStruct by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub FatigueStruct(FatigueStructFields): AbstractStruct, "com.openrsc.server.net.rsc.struct.outgoing.FatigueStruct" [] {
        server_fatigue: i32,
    }
    methods {
    }
}

impl FatigueStruct {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractStruct::init(self);
    }
}
