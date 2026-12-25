// Translated from com.openrsc.server.net.rsc.struct.outgoing.ShopStruct by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub OutgoingShopStruct(OutgoingShopStructFields): AbstractStruct, "com.openrsc.server.net.rsc.struct.outgoing.ShopStruct" [] {
        items_stock_size: i32,
        is_general_store: i32,
        sell_modifier: i32,
        buy_modifier: i32,
        stock_sensitivity: i32,
        catalog_i_ds: Array<i32>,
        amount: Array<i32>,
        base_amount: Array<i32>,
        price: Array<i32>,
    }
    methods {
    }
}

impl OutgoingShopStruct {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractStruct::init(self);
    }
}
