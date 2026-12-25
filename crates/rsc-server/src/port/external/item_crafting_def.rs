// Translated from com.openrsc.server.external.ItemCraftingDef by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub ItemCraftingDef(ItemCraftingDefFields): Obj, "com.openrsc.server.external.ItemCraftingDef" [] {
        exp: i32,
        item_id: i32,
        required_lvl: i32,
        gem_id: i32,
    }
    methods {
    }
}

impl ItemCraftingDef {
    pub fn get_exp(&self) -> i32 {
        return self.f().exp.get();
    }
    pub fn get_item_id(&self) -> i32 {
        return self.f().item_id.get();
    }
    pub fn get_req_level(&self) -> i32 {
        return self.f().required_lvl.get();
    }
    pub fn get_req_gem(&self) -> i32 {
        return self.f().gem_id.get();
    }
}
