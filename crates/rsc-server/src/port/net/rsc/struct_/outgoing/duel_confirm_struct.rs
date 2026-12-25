// Translated from com.openrsc.server.net.rsc.struct.outgoing.DuelConfirmStruct by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub DuelConfirmStruct(DuelConfirmStructFields): AbstractStruct, "com.openrsc.server.net.rsc.struct.outgoing.DuelConfirmStruct" [] {
        target_player: Str,
        opponent_duel_count: i32,
        opponent_catalog_i_ds: Array<i32>,
        opponent_amounts: Array<i32>,
        opponent_noted: Array<i32>,
        my_count: i32,
        my_catalog_i_ds: Array<i32>,
        my_amounts: Array<i32>,
        my_noted: Array<i32>,
        disallow_retreat: i32,
        disallow_magic: i32,
        disallow_prayer: i32,
        disallow_weapons: i32,
    }
    methods {
    }
}

impl DuelConfirmStruct {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractStruct::init(self);
    }
}
