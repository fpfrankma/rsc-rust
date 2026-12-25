// Translated from com.openrsc.server.external.ItemGemDef by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub ItemGemDef(ItemGemDefFields): Obj, "com.openrsc.server.external.ItemGemDef" [] {
        exp: i32,
        gem_id: i32,
        required_lvl: i32,
    }
    methods {
    }
}

impl ItemGemDef {
    pub fn get_exp(&self) -> i32 {
        return self.f().exp.get();
    }
    pub fn get_gem_id(&self) -> i32 {
        return self.f().gem_id.get();
    }
    pub fn get_req_level(&self) -> i32 {
        return self.f().required_lvl.get();
    }
}
