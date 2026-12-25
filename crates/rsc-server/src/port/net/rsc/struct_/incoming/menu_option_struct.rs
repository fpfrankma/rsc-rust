// Translated from com.openrsc.server.net.rsc.struct.incoming.MenuOptionStruct by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub IncomingMenuOptionStruct(IncomingMenuOptionStructFields): AbstractStruct, "com.openrsc.server.net.rsc.struct.incoming.MenuOptionStruct" [] {
        option: i32,
    }
    methods {
    }
}

impl IncomingMenuOptionStruct {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractStruct::init(self);
    }
}
