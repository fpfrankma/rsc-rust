// Translated from com.openrsc.server.net.rsc.struct.outgoing.GameSettingsStruct by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub GameSettingsStruct(GameSettingsStructFields): AbstractStruct, "com.openrsc.server.net.rsc.struct.outgoing.GameSettingsStruct" [] {
        camera_mode_auto: i32,
        mouse_button_one: i32,
        sound_disabled: i32,
        player_killer: i32,
        pk_changes_left: i32,
        custom_options: List<Option<i32>>,
    }
    methods {
    }
}

impl GameSettingsStruct {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractStruct::init(self);
    }
}
