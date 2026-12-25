// Translated from com.openrsc.server.external.SkillSuccessRate by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub SkillSuccessRate(SkillSuccessRateFields): Obj, "com.openrsc.server.external.SkillSuccessRate" [] {
        required_level: i32,
        low_rate: i32,
        high_rate: i32,
    }
    methods {
    }
}

impl SkillSuccessRate {
    pub fn new(low: i32, high: i32, req: i32) -> Self {
        let this = Self::create();
        this.init(low, high, req);
        this
    }
    pub fn init(&self, low: i32, high: i32, req: i32) {
        self.f().required_level.set(req);
        self.f().low_rate.set(low);
        self.f().high_rate.set(high);
    }
}
