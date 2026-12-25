// Translated from com.openrsc.server.model.entity.update.Damage by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Damage(DamageFields): Obj, "com.openrsc.server.model.entity.update.Damage" [] {
        mob: Mob,
        damage: i32,
        index: i32,
    }
    methods {
    }
}

impl Damage {
    pub fn new(mob: &Mob, damage: i32) -> Self {
        let this = Self::create();
        this.init(mob, damage);
        this
    }
    pub fn init(&self, mob: &Mob, damage: i32) {
        self.f().mob.set(mob.clone());
        self.set_damage(damage);
        self.set_index(mob.get_index());
    }
    pub fn get_cur_hits(&self) -> i32 {
        return self.f().mob.get().get_skills().get_level(Skill::HITS().get().id().unwrap());
    }
    pub fn get_damage(&self) -> i32 {
        return self.f().damage.get();
    }
    pub fn set_damage(&self, damage: i32) {
        self.f().damage.set(damage);
    }
    pub fn get_max_hits(&self) -> i32 {
        return self.f().mob.get().get_skills().get_max_stat(Skill::HITS().get().id().unwrap());
    }
    pub fn get_index(&self) -> i32 {
        return self.f().index.get();
    }
    pub fn set_index(&self, index: i32) {
        self.f().index.set(index);
    }
}
