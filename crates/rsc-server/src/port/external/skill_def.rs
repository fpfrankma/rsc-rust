// Translated from com.openrsc.server.external.SkillDef by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub SkillDef(SkillDefFields): Obj, "com.openrsc.server.external.SkillDef" [] {
        id: i32,
        long_name: Str,
        short_name: Str,
        exp_curve: SkillDefEXPCURVE,
        min_level: i32,
        max_level: i32,
    }
    methods {
    }
}

impl SkillDef {
    pub fn new(long_name: &Str, short_name: &Str, min_level: i32, max_level: i32, curve: SkillDefEXPCURVE, id: i32) -> Self {
        let this = Self::create();
        this.init(long_name, short_name, min_level, max_level, curve, id);
        this
    }
    pub fn init(&self, long_name: &Str, short_name: &Str, min_level: i32, max_level: i32, curve: SkillDefEXPCURVE, id: i32) {
        self.f().long_name.set(long_name.clone());
        self.f().short_name.set(short_name.clone());
        self.f().min_level.set(min_level);
        self.f().max_level.set(max_level);
        self.f().exp_curve.set(curve);
        self.f().id.set(id);
    }
    pub fn get_long_name(&self) -> Str {
        return self.f().long_name.get();
    }
    pub fn get_short_name(&self) -> Str {
        return self.f().short_name.get();
    }
    pub fn get_exp_curve(&self) -> SkillDefEXPCURVE {
        return self.f().exp_curve.get();
    }
    pub fn get_min_level(&self) -> i32 {
        return self.f().min_level.get();
    }
}

java_enum! {
    pub SkillDefEXPCURVE(SkillDefEXPCURVEFields) "com.openrsc.server.external.SkillDef$EXP_CURVE" [] {
    }
    constants {
        ORIGINAL = 0 => |it| it.init();
    }
}

impl SkillDefEXPCURVE {
    pub fn init(&self) {
    }
}
