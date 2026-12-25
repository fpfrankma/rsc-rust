// Translated from com.openrsc.server.net.rsc.struct.outgoing.WorldInfoStruct by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub WorldInfoStruct(WorldInfoStructFields): AbstractStruct, "com.openrsc.server.net.rsc.struct.outgoing.WorldInfoStruct" [] {
        server_index: i32,
        plane_width: i32,
        plane_height: i32,
        plane_floor: i32,
        distance_between_floors: i32,
    }
    methods {
    }
}

impl WorldInfoStruct {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractStruct::init(self);
    }
}
