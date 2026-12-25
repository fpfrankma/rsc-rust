// Translated from com.openrsc.server.external.ItemArrowHeadDef by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub ItemArrowHeadDef(ItemArrowHeadDefFields): Obj, "com.openrsc.server.external.ItemArrowHeadDef" [] {
        arrow_id: i32,
        exp: i32,
        required_lvl: i32,
    }
    methods {
    }
}

impl ItemArrowHeadDef {
    pub fn get_arrow_id(&self) -> i32 {
        return self.f().arrow_id.get();
    }
    pub fn get_exp(&self) -> i32 {
        return self.f().exp.get();
    }
    pub fn get_req_level(&self) -> i32 {
        return self.f().required_lvl.get();
    }
}
