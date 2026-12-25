// Translated from com.openrsc.server.database.struct.PlayerNpcKills by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub PlayerNpcKills(PlayerNpcKillsFields): Obj, "com.openrsc.server.database.struct.PlayerNpcKills" [] {
        npc_id: i32,
        kill_count: i32,
    }
    methods {
    }
}

impl PlayerNpcKills {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
}
