// Translated from com.openrsc.server.net.rsc.struct.outgoing.WelcomeInfoStruct by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub WelcomeInfoStruct(WelcomeInfoStructFields): AbstractStruct, "com.openrsc.server.net.rsc.struct.outgoing.WelcomeInfoStruct" [] {
        last_ip: Str,
        days_since_login: i32,
        days_since_recovery_change: i32,
        unread_messages: i32,
    }
    methods {
    }
}

impl WelcomeInfoStruct {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractStruct::init(self);
        self.f().days_since_recovery_change.set(-1);
    }
}
