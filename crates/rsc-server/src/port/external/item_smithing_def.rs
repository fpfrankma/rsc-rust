// Translated from com.openrsc.server.external.ItemSmithingDef by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub ItemSmithingDef(ItemSmithingDefFields): Obj, "com.openrsc.server.external.ItemSmithingDef" [] {
        amount: i32,
        bars: i32,
        item_id: i32,
        level: i32,
    }
    methods {
    }
}

impl ItemSmithingDef {
    pub fn get_amount(&self) -> i32 {
        return self.f().amount.get();
    }
    pub fn get_item_id(&self) -> i32 {
        return self.f().item_id.get();
    }
    pub fn get_required_bars(&self) -> i32 {
        return self.f().bars.get();
    }
    pub fn get_required_level(&self) -> i32 {
        return self.f().level.get();
    }
}
