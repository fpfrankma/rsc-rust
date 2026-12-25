// Translated from com.openrsc.server.net.rsc.struct.incoming.ShopStruct by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub IncomingShopStruct(IncomingShopStructFields): AbstractStruct, "com.openrsc.server.net.rsc.struct.incoming.ShopStruct" [] {
        catalog_id: i32,
        stock_amount: i32,
        amount: i32,
    }
    methods {
    }
}

impl IncomingShopStruct {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractStruct::init(self);
    }
}
