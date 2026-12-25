// Translated from com.openrsc.server.net.rsc.struct.incoming.WalkStruct by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub WalkStruct(WalkStructFields): AbstractStruct, "com.openrsc.server.net.rsc.struct.incoming.WalkStruct" [] {
        first_step: Point,
        steps: List<Point>,
    }
    methods {
    }
}

impl WalkStruct {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractStruct::init(self);
        self.f().steps.set(List::<Point>::new());
    }
}
