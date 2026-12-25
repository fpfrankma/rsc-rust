// Translated from com.openrsc.server.net.rsc.struct.incoming.PrayerStruct by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub PrayerStruct(PrayerStructFields): AbstractStruct, "com.openrsc.server.net.rsc.struct.incoming.PrayerStruct" [] {
        prayer_id: i32,
    }
    methods {
    }
}

impl PrayerStruct {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractStruct::init(self);
    }
}
