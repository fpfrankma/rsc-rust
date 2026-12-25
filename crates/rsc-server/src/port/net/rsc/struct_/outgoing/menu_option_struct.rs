// Translated from com.openrsc.server.net.rsc.struct.outgoing.MenuOptionStruct by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub OutgoingMenuOptionStruct(OutgoingMenuOptionStructFields): AbstractStruct, "com.openrsc.server.net.rsc.struct.outgoing.MenuOptionStruct" [] {
        num_options: i32,
        option_texts: Array<Str>,
    }
    methods {
    }
}

impl OutgoingMenuOptionStruct {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractStruct::init(self);
    }
}
