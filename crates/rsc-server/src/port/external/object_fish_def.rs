// Translated from com.openrsc.server.external.ObjectFishDef by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub ObjectFishDef(ObjectFishDefFields): Obj, "com.openrsc.server.external.ObjectFishDef" [] {
        exp: i32,
        fish_id: i32,
        required_level: i32,
        low_rate: i32,
        high_rate: i32,
        bounds: SkillSuccessRate,
        rate: Array<f64>,
    }
    methods {
    }
}

impl ObjectFishDef {
    pub fn get_exp(&self) -> i32 {
        return self.f().exp.get();
    }
    pub fn get_id(&self) -> i32 {
        return self.f().fish_id.get();
    }
    pub fn get_req_level(&self) -> i32 {
        return self.f().required_level.get();
    }
    pub fn get_rate(&self, level: i32) -> f64 {
        return self.f().rate.get().at(level);
    }
}
