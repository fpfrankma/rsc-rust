// Translated from com.openrsc.server.net.rsc.struct.outgoing.CombatStyleStruct by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub OutgoingCombatStyleStruct(OutgoingCombatStyleStructFields): AbstractStruct, "com.openrsc.server.net.rsc.struct.outgoing.CombatStyleStruct" [] {
        combat_style: i32,
    }
    methods {
    }
}

impl OutgoingCombatStyleStruct {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractStruct::init(self);
    }
}
