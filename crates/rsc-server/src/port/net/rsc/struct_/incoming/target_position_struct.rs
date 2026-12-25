// Translated from com.openrsc.server.net.rsc.struct.incoming.TargetPositionStruct by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub TargetPositionStruct(TargetPositionStructFields): AbstractStruct, "com.openrsc.server.net.rsc.struct.incoming.TargetPositionStruct" [] {
        coordinate: Point,
        item_id: i32,
    }
    methods {
    }
}

impl TargetPositionStruct {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractStruct::init(self);
    }
}
