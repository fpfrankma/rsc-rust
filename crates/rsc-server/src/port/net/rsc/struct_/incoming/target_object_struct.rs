// Translated from com.openrsc.server.net.rsc.struct.incoming.TargetObjectStruct by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub TargetObjectStruct(TargetObjectStructFields): AbstractStruct, "com.openrsc.server.net.rsc.struct.incoming.TargetObjectStruct" [] {
        coord_object: Point,
        direction: i32,
    }
    methods {
    }
}

impl TargetObjectStruct {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractStruct::init(self);
        self.f().direction.set(0);
    }
}
