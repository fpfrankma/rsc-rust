// Translated from com.openrsc.server.net.rsc.struct.incoming.SecuritySettingsStruct by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub SecuritySettingsStruct(SecuritySettingsStructFields): AbstractStruct, "com.openrsc.server.net.rsc.struct.incoming.SecuritySettingsStruct" [] {
        passwords: Array<Str>,
        questions: Array<Str>,
        answers: Array<Str>,
        details: Array<Str>,
    }
    methods {
    }
}

impl SecuritySettingsStruct {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractStruct::init(self);
    }
}
