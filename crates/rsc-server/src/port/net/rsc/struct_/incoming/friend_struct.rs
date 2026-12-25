// Translated from com.openrsc.server.net.rsc.struct.incoming.FriendStruct by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub FriendStruct(FriendStructFields): AbstractStruct, "com.openrsc.server.net.rsc.struct.incoming.FriendStruct" [] {
        player: Str,
        message: Str,
    }
    methods {
    }
}

impl FriendStruct {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractStruct::init(self);
    }
}
