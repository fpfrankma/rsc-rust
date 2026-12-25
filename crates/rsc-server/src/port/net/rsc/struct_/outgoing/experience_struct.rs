// Translated from com.openrsc.server.net.rsc.struct.outgoing.ExperienceStruct by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub ExperienceStruct(ExperienceStructFields): AbstractStruct, "com.openrsc.server.net.rsc.struct.outgoing.ExperienceStruct" [] {
        stat_id: i32,
        experience: i32,
    }
    methods {
    }
}

impl ExperienceStruct {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractStruct::init(self);
    }
}
