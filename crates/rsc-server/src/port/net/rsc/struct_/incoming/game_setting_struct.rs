// Translated from com.openrsc.server.net.rsc.struct.incoming.GameSettingStruct by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub GameSettingStruct(GameSettingStructFields): AbstractStruct, "com.openrsc.server.net.rsc.struct.incoming.GameSettingStruct" [] {
        index: i32,
        value: i32,
        camera_mode_auto: i32,
        player_killer: i32,
        mouse_button_one: i32,
        sound_disabled: i32,
    }
    methods {
    }
}

impl GameSettingStruct {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractStruct::init(self);
    }
}
