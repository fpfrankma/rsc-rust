// Translated from com.openrsc.server.model.MenuOptionListener by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub MenuOptionListener(MenuOptionListenerFields): Obj, "com.openrsc.server.model.MenuOptionListener" [] {
        options: Array<Str>,
        owner: Player,
    }
    methods {
    }
}

impl MenuOptionListener {
    pub fn new(options: &Array<Str>) -> Self {
        let this = Self::create();
        this.init(options);
        this
    }
    pub fn init(&self, options: &Array<Str>) {
        self.f().options.set(options.clone());
    }
    pub fn get_option(&self, index: i32) -> Str {
        if index < 0 || index >= self.f().options.get().len() {
            return null();
        }
        return self.f().options.get().at(index);
    }
    pub fn handle_reply(&self, option: i32, reply: &Str) {
        self.get_owner().set_option(option);
    }
    pub fn set_owner(&self, owner: &Player) {
        self.f().owner.set(owner.clone());
    }
    pub fn get_owner(&self) -> Player {
        return self.f().owner.get();
    }
}
