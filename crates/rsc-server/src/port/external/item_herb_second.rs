// Translated from com.openrsc.server.external.ItemHerbSecond by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub ItemHerbSecond(ItemHerbSecondFields): Obj, "com.openrsc.server.external.ItemHerbSecond" [] {
        exp: i32,
        potion_id: i32,
        required_lvl: i32,
        second_id: i32,
        unfinished_id: i32,
    }
    methods {
    }
}

impl ItemHerbSecond {
    pub fn get_exp(&self) -> i32 {
        return self.f().exp.get();
    }
    pub fn get_potion_id(&self) -> i32 {
        return self.f().potion_id.get();
    }
    pub fn get_req_level(&self) -> i32 {
        return self.f().required_lvl.get();
    }
    pub fn get_second_id(&self) -> i32 {
        return self.f().second_id.get();
    }
    pub fn get_unfinished_id(&self) -> i32 {
        return self.f().unfinished_id.get();
    }
}
