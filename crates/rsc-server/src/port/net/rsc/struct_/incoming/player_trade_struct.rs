// Translated from com.openrsc.server.net.rsc.struct.incoming.PlayerTradeStruct by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub PlayerTradeStruct(PlayerTradeStructFields): AbstractStruct, "com.openrsc.server.net.rsc.struct.incoming.PlayerTradeStruct" [] {
        target_player_id: i32,
        trade_count: i32,
        trade_catalog_i_ds: Array<i32>,
        trade_amounts: Array<i32>,
        trade_noted: Array<bool>,
        trade_accepted: i32,
    }
    methods {
    }
}

impl PlayerTradeStruct {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractStruct::init(self);
    }
}
