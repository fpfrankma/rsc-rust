// Translated from com.openrsc.server.net.rsc.struct.outgoing.FriendListStruct by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub FriendListStruct(FriendListStructFields): AbstractStruct, "com.openrsc.server.net.rsc.struct.outgoing.FriendListStruct" [] {
        list_size: i32,
        name: Array<Str>,
        former_name: Array<Str>,
        online_status: Array<i32>,
        world_number: Array<i32>,
    }
    methods {
    }
}

impl FriendListStruct {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractStruct::init(self);
    }
}
