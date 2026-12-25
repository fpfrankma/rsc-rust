// Translated from com.openrsc.server.net.rsc.struct.outgoing.PlayerOnTutorialStruct by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub PlayerOnTutorialStruct(PlayerOnTutorialStructFields): AbstractStruct, "com.openrsc.server.net.rsc.struct.outgoing.PlayerOnTutorialStruct" [] {
        on_tutorial: i32,
    }
    methods {
    }
}

impl PlayerOnTutorialStruct {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractStruct::init(self);
    }
}
