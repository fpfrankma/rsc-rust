// Translated from com.openrsc.server.net.rsc.struct.outgoing.PrivacySettingsStruct by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub OutgoingPrivacySettingsStruct(OutgoingPrivacySettingsStructFields): AbstractStruct, "com.openrsc.server.net.rsc.struct.outgoing.PrivacySettingsStruct" [] {
        hide_status: i32,
        block_chat: i32,
        block_private: i32,
        block_trade: i32,
        block_duel: i32,
    }
    methods {
    }
}

impl OutgoingPrivacySettingsStruct {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractStruct::init(self);
    }
}
