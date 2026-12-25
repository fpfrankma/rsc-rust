// Translated from com.openrsc.server.model.entity.update.HpUpdate by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub HpUpdate(HpUpdateFields): Obj, "com.openrsc.server.model.entity.update.HpUpdate" [] {
        mob: Mob,
        index: i32,
    }
    methods {
    }
}

impl HpUpdate {
    pub fn get_cur_hits(&self) -> i32 {
        return self.f().mob.get().get_skills().get_level(Skill::HITS().get().id().unwrap());
    }
    pub fn get_max_hits(&self) -> i32 {
        return self.f().mob.get().get_skills().get_max_stat(Skill::HITS().get().id().unwrap());
    }
    pub fn get_index(&self) -> i32 {
        return self.f().index.get();
    }
}
