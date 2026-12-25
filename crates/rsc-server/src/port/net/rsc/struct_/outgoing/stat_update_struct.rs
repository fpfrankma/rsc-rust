// Translated from com.openrsc.server.net.rsc.struct.outgoing.StatUpdateStruct by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub StatUpdateStruct(StatUpdateStructFields): AbstractStruct, "com.openrsc.server.net.rsc.struct.outgoing.StatUpdateStruct" [] {
        stat_id: i32,
        current_level: i32,
        max_level: i32,
        experience: i32,
    }
    methods {
    }
}

impl StatUpdateStruct {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractStruct::init(self);
    }
}
