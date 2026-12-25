// Translated from com.openrsc.server.database.struct.PlayerLoginData by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub PlayerLoginData(PlayerLoginDataFields): Obj, "com.openrsc.server.database.struct.PlayerLoginData" [] {
        username: Str,
        id: i32,
        group_id: i32,
        password: Str,
        salt: Str,
        banned: i64,
    }
    methods {
    }
}

impl PlayerLoginData {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        self.f().username.set(s("-unset-"));
    }
}
