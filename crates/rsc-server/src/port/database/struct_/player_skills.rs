// Translated from com.openrsc.server.database.struct.PlayerSkills by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub PlayerSkills(PlayerSkillsFields): Obj, "com.openrsc.server.database.struct.PlayerSkills" [] {
        skill_id: i32,
        skill_level: i32,
    }
    methods {
    }
}

impl PlayerSkills {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
}
