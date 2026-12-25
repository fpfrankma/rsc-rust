// Translated from com.openrsc.server.plugins.triggers.PlayerKilledPlayerTrigger by tools/translate. Do not edit.

use crate::prelude::*;

interface! { pub PlayerKilledPlayerTrigger "com.openrsc.server.plugins.triggers.PlayerKilledPlayerTrigger" [] }

impl PlayerKilledPlayerTrigger {
    pub fn on_player_killed_player<'a>(&'a self, killer: &'a Player, killed: &'a Player) -> Later<'a, ()> {
        match self.find::<for<'b> fn(&'b Obj, &'b Player, &'b Player) -> Later<'b, ()>>(PLAYER_KILLED_PLAYER_TRIGGER_ON_PLAYER_KILLED_PLAYER) {
            Some(found) => found(self.obj_ref(), killer, killed),
            None => missing("plugins.triggers.PlayerKilledPlayerTrigger.onPlayerKilledPlayer(com.openrsc.server.model.entity.player.Player,com.openrsc.server.model.entity.player.Player)"),
        }
    }
    pub fn block_player_killed_player(&self, killer: &Player, killed: &Player) -> bool {
        match self.find::<fn(&Obj, &Player, &Player) -> bool>(PLAYER_KILLED_PLAYER_TRIGGER_BLOCK_PLAYER_KILLED_PLAYER) {
            Some(found) => found(self.obj_ref(), killer, killed),
            None => missing("plugins.triggers.PlayerKilledPlayerTrigger.blockPlayerKilledPlayer(com.openrsc.server.model.entity.player.Player,com.openrsc.server.model.entity.player.Player)"),
        }
    }
}
