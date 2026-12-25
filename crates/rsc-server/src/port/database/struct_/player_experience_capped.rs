// Translated from com.openrsc.server.database.struct.PlayerExperienceCapped by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub PlayerExperienceCapped(PlayerExperienceCappedFields): Obj, "com.openrsc.server.database.struct.PlayerExperienceCapped" [] {
        skill_id: i32,
        date_when_capped: i64,
    }
    methods {
    }
}

impl PlayerExperienceCapped {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
}
