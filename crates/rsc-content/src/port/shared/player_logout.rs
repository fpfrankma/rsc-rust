// Translated from com.openrsc.server.plugins.shared.PlayerLogout by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub PlayerLogout(PlayerLogoutFields): Obj, "com.openrsc.server.plugins.shared.PlayerLogout" [PlayerLogoutTrigger] {
    }
    methods {
        PLAYER_LOGOUT_TRIGGER_ON_PLAYER_LOGOUT: for<'b> fn(&'b Obj, &'b Player) -> Later<'b, ()> = |this, player| PlayerLogout::of(this).on_player_logout(player);
        PLAYER_LOGOUT_TRIGGER_BLOCK_PLAYER_LOGOUT: fn(&Obj, &Player) -> bool = |this, player| PlayerLogout::of(this).block_player_logout(player);
    }
}

impl PlayerLogout {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn on_player_logout<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
        })
    }
    pub fn block_player_logout(&self, player: &Player) -> bool {
        return false;
    }
}
