// Translated from com.openrsc.server.plugins.shared.PlayerDeath by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub PlayerDeath(PlayerDeathFields): Obj, "com.openrsc.server.plugins.shared.PlayerDeath" [PlayerDeathTrigger] {
    }
    methods {
        PLAYER_DEATH_TRIGGER_ON_PLAYER_DEATH: for<'b> fn(&'b Obj, &'b Player) -> Later<'b, ()> = |this, player| PlayerDeath::of(this).on_player_death(player);
        PLAYER_DEATH_TRIGGER_BLOCK_PLAYER_DEATH: fn(&Obj, &Player) -> bool = |this, player| PlayerDeath::of(this).block_player_death(player);
    }
}

impl PlayerDeath {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn on_player_death<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
        })
    }
    pub fn block_player_death(&self, player: &Player) -> bool {
        return false;
    }
}
