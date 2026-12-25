// Translated from com.openrsc.server.database.struct.PlayerIgnore by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub PlayerIgnore(PlayerIgnoreFields): Obj, "com.openrsc.server.database.struct.PlayerIgnore" [] {
        ignored_username_hash: i64,
        ignored_former_username_hash: i64,
    }
    methods {
    }
}

impl PlayerIgnore {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
}
