// Translated from com.openrsc.server.net.rsc.struct.outgoing.TeleBubbleStruct by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub TeleBubbleStruct(TeleBubbleStructFields): AbstractStruct, "com.openrsc.server.net.rsc.struct.outgoing.TeleBubbleStruct" [] {
        is_grab: i32,
        local_point: Point,
    }
    methods {
    }
}

impl TeleBubbleStruct {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractStruct::init(self);
    }
}
