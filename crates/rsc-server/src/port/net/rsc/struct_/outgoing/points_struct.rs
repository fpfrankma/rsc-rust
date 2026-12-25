// Translated from com.openrsc.server.net.rsc.struct.outgoing.PointsStruct by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub PointsStruct(PointsStructFields): AbstractStruct, "com.openrsc.server.net.rsc.struct.outgoing.PointsStruct" [] {
        amount: i64,
    }
    methods {
    }
}

impl PointsStruct {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractStruct::init(self);
    }
}
