// Translated from com.openrsc.server.database.struct.PlayerFriend by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub PlayerFriend(PlayerFriendFields): Obj, "com.openrsc.server.database.struct.PlayerFriend" [] {
        player_hash: i64,
        player_name: Str,
        former_name: Str,
        group_id: i32,
    }
    methods {
    }
}

impl PlayerFriend {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        self.f().group_id.set(10);
    }
}
