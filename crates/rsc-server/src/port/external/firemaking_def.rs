// Translated from com.openrsc.server.external.FiremakingDef by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub FiremakingDef(FiremakingDefFields): Obj, "com.openrsc.server.external.FiremakingDef" [] {
        exp: i32,
        length: i32,
        level: i32,
    }
    methods {
    }
}

impl FiremakingDef {
    pub fn get_exp(&self) -> i32 {
        return self.f().exp.get();
    }
    pub fn get_length(&self) -> i32 {
        return self.f().length.get() * 1000;
    }
    pub fn get_required_level(&self) -> i32 {
        return self.f().level.get();
    }
}
