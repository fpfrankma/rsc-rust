// Translated from com.openrsc.server.net.rsc.struct.outgoing.IronManStruct by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub IronManStruct(IronManStructFields): AbstractStruct, "com.openrsc.server.net.rsc.struct.outgoing.IronManStruct" [] {
        interface_id: i32,
        action_id: i32,
        ironman_type: i32,
        ironman_restriction: i32,
    }
    methods {
    }
}

impl IronManStruct {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractStruct::init(self);
        self.f().interface_id.set(2);
    }
}
