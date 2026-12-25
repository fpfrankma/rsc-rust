// Translated from com.openrsc.server.net.rsc.struct.incoming.CommandStruct by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub CommandStruct(CommandStructFields): AbstractStruct, "com.openrsc.server.net.rsc.struct.incoming.CommandStruct" [] {
        command: Str,
    }
    methods {
    }
}

impl CommandStruct {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractStruct::init(self);
    }
}
