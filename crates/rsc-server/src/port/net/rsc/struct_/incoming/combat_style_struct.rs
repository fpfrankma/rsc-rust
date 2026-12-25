// Translated from com.openrsc.server.net.rsc.struct.incoming.CombatStyleStruct by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub IncomingCombatStyleStruct(IncomingCombatStyleStructFields): AbstractStruct, "com.openrsc.server.net.rsc.struct.incoming.CombatStyleStruct" [] {
        style: i32,
    }
    methods {
    }
}

impl IncomingCombatStyleStruct {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractStruct::init(self);
    }
}
