// Translated from com.openrsc.server.net.rsc.struct.outgoing.DuelSettingsStruct by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub DuelSettingsStruct(DuelSettingsStructFields): AbstractStruct, "com.openrsc.server.net.rsc.struct.outgoing.DuelSettingsStruct" [] {
        disallow_retreat: i32,
        disallow_magic: i32,
        disallow_prayer: i32,
        disallow_weapons: i32,
    }
    methods {
    }
}

impl DuelSettingsStruct {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractStruct::init(self);
    }
}
