// Translated from com.openrsc.server.net.rsc.struct.outgoing.DuelStakeStruct by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub DuelStakeStruct(DuelStakeStructFields): AbstractStruct, "com.openrsc.server.net.rsc.struct.outgoing.DuelStakeStruct" [] {
        count: i32,
        catalog_i_ds: Array<i32>,
        amounts: Array<i32>,
        noted: Array<i32>,
    }
    methods {
    }
}

impl DuelStakeStruct {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractStruct::init(self);
    }
}
