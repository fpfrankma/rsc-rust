// Translated from com.openrsc.server.net.rsc.struct.outgoing.PlaySoundStruct by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub PlaySoundStruct(PlaySoundStructFields): AbstractStruct, "com.openrsc.server.net.rsc.struct.outgoing.PlaySoundStruct" [] {
        sound_name: Str,
    }
    methods {
    }
}

impl PlaySoundStruct {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractStruct::init(self);
    }
}
