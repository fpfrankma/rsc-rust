// Translated from com.openrsc.server.net.rsc.struct.outgoing.TrawlerUpdateStruct by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub TrawlerUpdateStruct(TrawlerUpdateStructFields): AbstractStruct, "com.openrsc.server.net.rsc.struct.outgoing.TrawlerUpdateStruct" [] {
        interface_id: i32,
        action_id: i32,
        water_level: i32,
        fish_caught: i32,
        minutes_left: i32,
        is_net_broken: i32,
    }
    methods {
    }
}

impl TrawlerUpdateStruct {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractStruct::init(self);
        self.f().interface_id.set(6);
    }
}
