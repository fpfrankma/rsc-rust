// Translated from com.openrsc.server.net.rsc.struct.incoming.PlayerDuelStruct by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub PlayerDuelStruct(PlayerDuelStructFields): AbstractStruct, "com.openrsc.server.net.rsc.struct.incoming.PlayerDuelStruct" [] {
        target_player_id: i32,
        duel_count: i32,
        duel_catalog_i_ds: Array<i32>,
        duel_amounts: Array<i32>,
        duel_noted: Array<bool>,
        disallow_retreat: i32,
        disallow_magic: i32,
        disallow_prayer: i32,
        disallow_weapons: i32,
    }
    methods {
    }
}

impl PlayerDuelStruct {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractStruct::init(self);
    }
}
