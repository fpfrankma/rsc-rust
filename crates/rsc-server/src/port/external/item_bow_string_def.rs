// Translated from com.openrsc.server.external.ItemBowStringDef by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub ItemBowStringDef(ItemBowStringDefFields): Obj, "com.openrsc.server.external.ItemBowStringDef" [] {
        bow_id: i32,
        exp: i32,
        required_lvl: i32,
    }
    methods {
    }
}

impl ItemBowStringDef {
    pub fn get_bow_id(&self) -> i32 {
        return self.f().bow_id.get();
    }
    pub fn get_exp(&self) -> i32 {
        return self.f().exp.get();
    }
    pub fn get_req_level(&self) -> i32 {
        return self.f().required_lvl.get();
    }
}
