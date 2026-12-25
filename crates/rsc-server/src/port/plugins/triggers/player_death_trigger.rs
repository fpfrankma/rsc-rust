// Translated from com.openrsc.server.plugins.triggers.PlayerDeathTrigger by tools/translate. Do not edit.

use crate::prelude::*;

interface! { pub PlayerDeathTrigger "com.openrsc.server.plugins.triggers.PlayerDeathTrigger" [] }

impl PlayerDeathTrigger {
    pub fn on_player_death<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        match self.find::<for<'b> fn(&'b Obj, &'b Player) -> Later<'b, ()>>(PLAYER_DEATH_TRIGGER_ON_PLAYER_DEATH) {
            Some(found) => found(self.obj_ref(), player),
            None => missing("plugins.triggers.PlayerDeathTrigger.onPlayerDeath(com.openrsc.server.model.entity.player.Player)"),
        }
    }
    pub fn block_player_death(&self, player: &Player) -> bool {
        match self.find::<fn(&Obj, &Player) -> bool>(PLAYER_DEATH_TRIGGER_BLOCK_PLAYER_DEATH) {
            Some(found) => found(self.obj_ref(), player),
            None => missing("plugins.triggers.PlayerDeathTrigger.blockPlayerDeath(com.openrsc.server.model.entity.player.Player)"),
        }
    }
}
