// Translated from com.openrsc.server.external.ItemHerbDef by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub ItemHerbDef(ItemHerbDefFields): Obj, "com.openrsc.server.external.ItemHerbDef" [] {
        potion_id: i32,
        required_lvl: i32,
    }
    methods {
    }
}

impl ItemHerbDef {
    pub fn get_potion_id(&self) -> i32 {
        return self.f().potion_id.get();
    }
    pub fn get_req_level(&self) -> i32 {
        return self.f().required_lvl.get();
    }
}
