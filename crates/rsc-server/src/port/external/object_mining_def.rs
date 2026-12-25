// Translated from com.openrsc.server.external.ObjectMiningDef by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub ObjectMiningDef(ObjectMiningDefFields): Obj, "com.openrsc.server.external.ObjectMiningDef" [] {
        exp: i32,
        required_lvl: i32,
        respawn_time: i32,
        ore_id: i32,
    }
    methods {
    }
}

impl ObjectMiningDef {
    pub fn get_exp(&self) -> i32 {
        return self.f().exp.get();
    }
    pub fn get_ore_id(&self) -> i32 {
        return self.f().ore_id.get();
    }
    pub fn get_req_level(&self) -> i32 {
        return self.f().required_lvl.get();
    }
    pub fn get_respawn_time(&self) -> i32 {
        return self.f().respawn_time.get();
    }
}
