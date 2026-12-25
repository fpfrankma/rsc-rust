// Translated from com.openrsc.server.net.rsc.struct.outgoing.FriendUpdateStruct by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub FriendUpdateStruct(FriendUpdateStructFields): AbstractStruct, "com.openrsc.server.net.rsc.struct.outgoing.FriendUpdateStruct" [] {
        name: Str,
        former_name: Str,
        online_status: i32,
        world_name: Str,
        world_number: i32,
    }
    methods {
    }
}

impl FriendUpdateStruct {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractStruct::init(self);
        self.f().former_name.set(s(""));
        self.f().world_name.set(s(""));
    }
}
