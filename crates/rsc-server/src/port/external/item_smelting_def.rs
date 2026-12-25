// Translated from com.openrsc.server.external.ItemSmeltingDef by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub ItemSmeltingDef(ItemSmeltingDefFields): Obj, "com.openrsc.server.external.ItemSmeltingDef" [] {
        bar_id: i32,
        exp: i32,
        req_ores: Array<ReqOreDef>,
        required_lvl: i32,
    }
    methods {
    }
}

impl ItemSmeltingDef {
    pub fn get_bar_id(&self) -> i32 {
        return self.f().bar_id.get();
    }
    pub fn get_exp(&self) -> i32 {
        return self.f().exp.get();
    }
    pub fn get_req_level(&self) -> i32 {
        return self.f().required_lvl.get();
    }
    pub fn get_req_ores(&self) -> Array<ReqOreDef> {
        return self.f().req_ores.get();
    }
}
