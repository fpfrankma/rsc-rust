// Translated from com.openrsc.server.external.ItemCookingDef by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub ItemCookingDef(ItemCookingDefFields): Obj, "com.openrsc.server.external.ItemCookingDef" [] {
        burned_id: i32,
        cooked_id: i32,
        exp: i32,
        required_lvl: i32,
    }
    methods {
    }
}

impl ItemCookingDef {
    pub fn get_burned_id(&self) -> i32 {
        return self.f().burned_id.get();
    }
    pub fn get_cooked_id(&self) -> i32 {
        return self.f().cooked_id.get();
    }
    pub fn get_exp(&self) -> i32 {
        return self.f().exp.get();
    }
    pub fn get_req_level(&self) -> i32 {
        return self.f().required_lvl.get();
    }
}
