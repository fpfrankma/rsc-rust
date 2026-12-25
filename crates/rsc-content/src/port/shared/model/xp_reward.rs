// Translated from com.openrsc.server.plugins.shared.model.XPReward by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub XPReward(XPRewardFields): Obj, "com.openrsc.server.plugins.shared.model.XPReward" [] {
        skill: Skill,
        base_xp: i32,
        var_xp: i32,
    }
    methods {
    }
}

impl XPReward {
    pub fn new(skill: &Skill, base_xp: i32, var_xp: i32) -> Self {
        let this = Self::create();
        this.init(skill, base_xp, var_xp);
        this
    }
    pub fn init(&self, skill: &Skill, base_xp: i32, var_xp: i32) {
        self.f().skill.set(skill.clone());
        self.f().base_xp.set(base_xp);
        self.f().var_xp.set(var_xp);
    }
    pub fn get_skill(&self) -> Skill {
        return self.f().skill.get();
    }
    pub fn get_base_xp(&self) -> i32 {
        return self.f().base_xp.get();
    }
    pub fn get_var_xp(&self) -> i32 {
        return self.f().var_xp.get();
    }
    pub fn copy_to(&self, skill: &Skill) -> XPReward {
        return XPReward::new(skill, self.f().base_xp.get(), self.f().var_xp.get());
    }
}
