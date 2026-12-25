// Translated from com.openrsc.server.net.rsc.struct.incoming.PlayerAppearanceStruct by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub PlayerAppearanceStruct(PlayerAppearanceStructFields): AbstractStruct, "com.openrsc.server.net.rsc.struct.incoming.PlayerAppearanceStruct" [] {
        head_restrictions: i8,
        head_type: i8,
        body_type: i8,
        must_equal2: i8,
        hair_colour: i32,
        top_colour: i32,
        trouser_colour: i32,
        skin_colour: i32,
        ironman_mode: i32,
        is_one_xp: i32,
    }
    methods {
    }
}

impl PlayerAppearanceStruct {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractStruct::init(self);
        self.f().ironman_mode.set(-1);
        self.f().is_one_xp.set(-1);
    }
}
