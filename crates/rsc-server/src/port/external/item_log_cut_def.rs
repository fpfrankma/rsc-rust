// Translated from com.openrsc.server.external.ItemLogCutDef by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub ItemLogCutDef(ItemLogCutDefFields): Obj, "com.openrsc.server.external.ItemLogCutDef" [] {
        longbow_exp: i32,
        longbow_id: i32,
        longbow_lvl: i32,
        shaft_amount: i32,
        shaft_lvl: i32,
        shortbow_exp: i32,
        shortbow_id: i32,
        shortbow_lvl: i32,
    }
    methods {
    }
}

impl ItemLogCutDef {
    pub fn get_longbow_exp(&self) -> i32 {
        return self.f().longbow_exp.get();
    }
    pub fn get_longbow_id(&self) -> i32 {
        return self.f().longbow_id.get();
    }
    pub fn get_longbow_lvl(&self) -> i32 {
        return self.f().longbow_lvl.get();
    }
    pub fn get_shaft_exp(&self) -> i32 {
        return self.f().shaft_amount.get() * 2;
    }
    pub fn get_shaft_lvl(&self) -> i32 {
        return self.f().shaft_lvl.get();
    }
    pub fn get_shortbow_exp(&self) -> i32 {
        return self.f().shortbow_exp.get();
    }
    pub fn get_shortbow_id(&self) -> i32 {
        return self.f().shortbow_id.get();
    }
    pub fn get_shortbow_lvl(&self) -> i32 {
        return self.f().shortbow_lvl.get();
    }
}
