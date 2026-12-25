// Translated from com.openrsc.server.net.rsc.struct.outgoing.ClearMobsStruct by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub ClearMobsStruct(ClearMobsStructFields): AbstractStruct, "com.openrsc.server.net.rsc.struct.outgoing.ClearMobsStruct" [] {
        indices: List<Option<i32>>,
    }
    methods {
    }
}

impl ClearMobsStruct {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractStruct::init(self);
    }
}
