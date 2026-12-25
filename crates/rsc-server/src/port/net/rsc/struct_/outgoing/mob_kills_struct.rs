// Translated from com.openrsc.server.net.rsc.struct.outgoing.MobKillsStruct by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub MobKillsStruct(MobKillsStructFields): AbstractStruct, "com.openrsc.server.net.rsc.struct.outgoing.MobKillsStruct" [] {
        total_count: i32,
        recent_npc_id: i32,
        recent_npc_kills: i32,
    }
    methods {
    }
}

impl MobKillsStruct {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractStruct::init(self);
    }
}
