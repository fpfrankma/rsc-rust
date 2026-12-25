// Translated from com.openrsc.server.database.struct.PlayerCache by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub PlayerCache(PlayerCacheFields): Obj, "com.openrsc.server.database.struct.PlayerCache" [] {
        type_: i32,
        key: Str,
        value: Str,
    }
    methods {
    }
}

impl PlayerCache {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
}
