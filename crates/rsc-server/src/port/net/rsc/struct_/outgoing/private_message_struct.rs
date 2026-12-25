// Translated from com.openrsc.server.net.rsc.struct.outgoing.PrivateMessageStruct by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub PrivateMessageStruct(PrivateMessageStructFields): AbstractStruct, "com.openrsc.server.net.rsc.struct.outgoing.PrivateMessageStruct" [] {
        player_name: Str,
        former_name: Str,
        message: Str,
        icon_sprite: i32,
        world_number: i32,
        total_sent_messages: i32,
    }
    methods {
    }
}

impl PrivateMessageStruct {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractStruct::init(self);
    }
}
