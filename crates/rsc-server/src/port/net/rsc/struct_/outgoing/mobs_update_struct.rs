// Translated from com.openrsc.server.net.rsc.struct.outgoing.MobsUpdateStruct by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub MobsUpdateStruct(MobsUpdateStructFields): AbstractStruct, "com.openrsc.server.net.rsc.struct.outgoing.MobsUpdateStruct" [] {
        mobs: List<Entry<Option<i32>, Option<i32>>>,
        mobs_update: List<Object>,
    }
    methods {
    }
}

impl MobsUpdateStruct {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractStruct::init(self);
    }
}
