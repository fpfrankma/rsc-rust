// Translated from com.openrsc.server.plugins.menu.Option by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub MenuOption(MenuOptionFields): Obj, "com.openrsc.server.plugins.menu.Option" [] {
        option: Str,
    }
    methods {
    }
}

impl MenuOption {
    pub fn init(&self, string: &Str) {
        self.f().option.set(string.clone());
    }
    pub fn action(&self) {
        match self.find::<fn(&Obj)>(MENU_OPTION_ACTION) {
            Some(found) => found(self.obj_ref()),
            None => missing("plugins.menu.Option.action()"),
        }
    }
    pub fn get_option(&self) -> Str {
        return self.f().option.get();
    }
}
