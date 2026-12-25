// Translated from com.openrsc.server.external.ItemPerfectCookingDef by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub ItemPerfectCookingDef(ItemPerfectCookingDefFields): Obj, "com.openrsc.server.external.ItemPerfectCookingDef" [] {
        required_lvl: i32,
    }
    methods {
    }
}

impl ItemPerfectCookingDef {
    pub fn get_req_level(&self) -> i32 {
        return self.f().required_lvl.get();
    }
}
