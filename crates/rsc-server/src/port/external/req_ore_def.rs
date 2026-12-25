// Translated from com.openrsc.server.external.ReqOreDef by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub ReqOreDef(ReqOreDefFields): Obj, "com.openrsc.server.external.ReqOreDef" [] {
        amount: i32,
        ore_id: i32,
    }
    methods {
    }
}

impl ReqOreDef {
    pub fn get_amount(&self) -> i32 {
        return self.f().amount.get();
    }
    pub fn get_id(&self) -> i32 {
        return self.f().ore_id.get();
    }
}
