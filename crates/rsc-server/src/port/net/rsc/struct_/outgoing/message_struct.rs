// Translated from com.openrsc.server.net.rsc.struct.outgoing.MessageStruct by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub MessageStruct(MessageStructFields): AbstractStruct, "com.openrsc.server.net.rsc.struct.outgoing.MessageStruct" [] {
        icon_sprite: i32,
        message_type_rs_id: i32,
        info_contained: i32,
        message: Str,
        sender_name: Str,
        color_string: Str,
    }
    methods {
    }
}

impl MessageStruct {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractStruct::init(self);
    }
}
