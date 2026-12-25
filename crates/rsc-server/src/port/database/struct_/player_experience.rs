// Translated from com.openrsc.server.database.struct.PlayerExperience by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub PlayerExperience(PlayerExperienceFields): Obj, "com.openrsc.server.database.struct.PlayerExperience" [] {
        skill_id: i32,
        experience: i32,
    }
    methods {
    }
}

impl PlayerExperience {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
}
