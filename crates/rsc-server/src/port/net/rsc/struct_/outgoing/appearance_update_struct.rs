// Translated from com.openrsc.server.net.rsc.struct.outgoing.AppearanceUpdateStruct by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub AppearanceUpdateStruct(AppearanceUpdateStructFields): AbstractStruct, "com.openrsc.server.net.rsc.struct.outgoing.AppearanceUpdateStruct" [] {
        info: List<Object>,
    }
    methods {
    }
}

impl AppearanceUpdateStruct {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractStruct::init(self);
    }
}
