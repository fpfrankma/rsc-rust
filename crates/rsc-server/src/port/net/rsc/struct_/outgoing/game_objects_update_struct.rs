// Translated from com.openrsc.server.net.rsc.struct.outgoing.GameObjectsUpdateStruct by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub GameObjectsUpdateStruct(GameObjectsUpdateStructFields): AbstractStruct, "com.openrsc.server.net.rsc.struct.outgoing.GameObjectsUpdateStruct" [] {
        objects: List<GameObjectLoc>,
    }
    methods {
    }
}

impl GameObjectsUpdateStruct {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractStruct::init(self);
    }
}
