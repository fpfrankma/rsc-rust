// Translated from com.openrsc.server.net.rsc.struct.incoming.SpellStruct by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub SpellStruct(SpellStructFields): AbstractStruct, "com.openrsc.server.net.rsc.struct.incoming.SpellStruct" [] {
        spell: Spells,
        target_index: i32,
        target_coord: Point,
        direction: i32,
    }
    methods {
    }
}

impl SpellStruct {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractStruct::init(self);
    }
}
