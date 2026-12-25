// Translated from com.openrsc.server.net.rsc.struct.outgoing.TradeConfirmStruct by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub TradeConfirmStruct(TradeConfirmStructFields): AbstractStruct, "com.openrsc.server.net.rsc.struct.outgoing.TradeConfirmStruct" [] {
        target_player: Str,
        opponent_trade_count: i32,
        opponent_catalog_i_ds: Array<i32>,
        opponent_amounts: Array<i32>,
        opponent_noted: Array<i32>,
        my_count: i32,
        my_catalog_i_ds: Array<i32>,
        my_amounts: Array<i32>,
        my_noted: Array<i32>,
    }
    methods {
    }
}

impl TradeConfirmStruct {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractStruct::init(self);
    }
}
