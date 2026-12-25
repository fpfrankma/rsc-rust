// Translated from com.openrsc.server.net.rsc.struct.outgoing.ProgressBarStruct by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub ProgressBarStruct(ProgressBarStructFields): AbstractStruct, "com.openrsc.server.net.rsc.struct.outgoing.ProgressBarStruct" [] {
        interface_id: i32,
        delay: i32,
        times_repeat: i32,
    }
    methods {
    }
}

impl ProgressBarStruct {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractStruct::init(self);
    }
}
