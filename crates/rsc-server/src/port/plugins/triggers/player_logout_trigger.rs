// Translated from com.openrsc.server.plugins.triggers.PlayerLogoutTrigger by tools/translate. Do not edit.

use crate::prelude::*;

interface! { pub PlayerLogoutTrigger "com.openrsc.server.plugins.triggers.PlayerLogoutTrigger" [] }

impl PlayerLogoutTrigger {
    pub fn on_player_logout<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        match self.find::<for<'b> fn(&'b Obj, &'b Player) -> Later<'b, ()>>(PLAYER_LOGOUT_TRIGGER_ON_PLAYER_LOGOUT) {
            Some(found) => found(self.obj_ref(), player),
            None => missing("plugins.triggers.PlayerLogoutTrigger.onPlayerLogout(com.openrsc.server.model.entity.player.Player)"),
        }
    }
    pub fn block_player_logout(&self, player: &Player) -> bool {
        match self.find::<fn(&Obj, &Player) -> bool>(PLAYER_LOGOUT_TRIGGER_BLOCK_PLAYER_LOGOUT) {
            Some(found) => found(self.obj_ref(), player),
            None => missing("plugins.triggers.PlayerLogoutTrigger.blockPlayerLogout(com.openrsc.server.model.entity.player.Player)"),
        }
    }
}
