// Translated from com.openrsc.server.net.rsc.struct.outgoing.ClearLocationsStruct by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub ClearLocationsStruct(ClearLocationsStructFields): AbstractStruct, "com.openrsc.server.net.rsc.struct.outgoing.ClearLocationsStruct" [] {
        points: List<Point>,
    }
    methods {
    }
}

impl ClearLocationsStruct {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractStruct::init(self);
    }
}
