// Translated from com.openrsc.server.net.rsc.struct.outgoing.PlayerOnBlackHoleStruct by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub PlayerOnBlackHoleStruct(PlayerOnBlackHoleStructFields): AbstractStruct, "com.openrsc.server.net.rsc.struct.outgoing.PlayerOnBlackHoleStruct" [] {
        on_black_hole: i32,
    }
    methods {
    }
}

impl PlayerOnBlackHoleStruct {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractStruct::init(self);
    }
}
