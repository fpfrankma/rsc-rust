// Translated from com.openrsc.server.net.rsc.struct.incoming.TargetMobStruct by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub TargetMobStruct(TargetMobStructFields): AbstractStruct, "com.openrsc.server.net.rsc.struct.incoming.TargetMobStruct" [] {
        server_index: i32,
    }
    methods {
    }
}

impl TargetMobStruct {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractStruct::init(self);
    }
}
