// Translated from com.openrsc.server.external.ItemUnIdentHerbDef by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub ItemUnIdentHerbDef(ItemUnIdentHerbDefFields): Obj, "com.openrsc.server.external.ItemUnIdentHerbDef" [] {
        exp: i32,
        required_lvl: i32,
        new_id: i32,
    }
    methods {
    }
}

impl ItemUnIdentHerbDef {
    pub fn get_exp(&self) -> i32 {
        return self.f().exp.get();
    }
    pub fn get_level_required(&self) -> i32 {
        return self.f().required_lvl.get();
    }
    pub fn get_new_id(&self) -> i32 {
        return self.f().new_id.get();
    }
}
