// Translated from com.openrsc.server.external.ItemDartTipDef by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub ItemDartTipDef(ItemDartTipDefFields): Obj, "com.openrsc.server.external.ItemDartTipDef" [] {
        dart_id: i32,
        exp: i32,
    }
    methods {
    }
}

impl ItemDartTipDef {
    pub fn get_dart_id(&self) -> i32 {
        return self.f().dart_id.get();
    }
    pub fn get_exp(&self) -> i32 {
        return self.f().exp.get();
    }
}
