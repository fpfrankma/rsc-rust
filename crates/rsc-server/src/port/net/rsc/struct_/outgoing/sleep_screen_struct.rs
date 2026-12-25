// Translated from com.openrsc.server.net.rsc.struct.outgoing.SleepScreenStruct by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub SleepScreenStruct(SleepScreenStructFields): AbstractStruct, "com.openrsc.server.net.rsc.struct.outgoing.SleepScreenStruct" [] {
        image: Array<i8>,
    }
    methods {
    }
}

impl SleepScreenStruct {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractStruct::init(self);
    }
}
