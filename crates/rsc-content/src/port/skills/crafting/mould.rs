// Translated from com.openrsc.server.plugins.authentic.skills.crafting.Mould by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Mould(MouldFields): Obj, "com.openrsc.server.plugins.authentic.skills.crafting.Mould" [] {
        menu_string: Str,
        item_id: i32,
        fail_string: Str,
    }
    methods {
    }
}

impl Mould {
    pub fn new(menu_string: &Str, item_id: i32, fail_string: &Str) -> Self {
        let this = Self::create();
        this.init(menu_string, item_id, fail_string);
        this
    }
    pub fn init(&self, menu_string: &Str, item_id: i32, fail_string: &Str) {
        self.f().menu_string.set(menu_string.clone());
        self.f().item_id.set(item_id);
        self.f().fail_string.set(fail_string.clone());
    }
}
