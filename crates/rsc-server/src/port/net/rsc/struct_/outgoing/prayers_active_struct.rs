// Translated from com.openrsc.server.net.rsc.struct.outgoing.PrayersActiveStruct by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub PrayersActiveStruct(PrayersActiveStructFields): AbstractStruct, "com.openrsc.server.net.rsc.struct.outgoing.PrayersActiveStruct" [] {
        prayer_active: Array<i32>,
    }
    methods {
    }
}

impl PrayersActiveStruct {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractStruct::init(self);
    }
}
