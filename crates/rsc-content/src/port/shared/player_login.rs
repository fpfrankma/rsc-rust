// Translated from com.openrsc.server.plugins.shared.PlayerLogin by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub PlayerLogin(PlayerLoginFields): Obj, "com.openrsc.server.plugins.shared.PlayerLogin" [PlayerLoginTrigger] {
    }
    methods {
        PLAYER_LOGIN_TRIGGER_ON_PLAYER_LOGIN: for<'b> fn(&'b Obj, &'b Player) -> Later<'b, ()> = |this, player| PlayerLogin::of(this).on_player_login(player);
        PLAYER_LOGIN_TRIGGER_BLOCK_PLAYER_LOGIN: fn(&Obj, &Player) -> bool = |this, player| PlayerLogin::of(this).block_player_login(player);
    }
}

impl PlayerLogin {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn on_player_login<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
        })
    }
    pub fn block_player_login(&self, player: &Player) -> bool {
        return false;
    }
}
