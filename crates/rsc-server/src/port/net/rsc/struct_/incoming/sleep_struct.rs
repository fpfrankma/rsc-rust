// Translated from com.openrsc.server.net.rsc.struct.incoming.SleepStruct by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub SleepStruct(SleepStructFields): AbstractStruct, "com.openrsc.server.net.rsc.struct.incoming.SleepStruct" [] {
        sleep_delay: i32,
        sleep_word: Str,
    }
    methods {
    }
}

impl SleepStruct {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractStruct::init(self);
    }
}
