// Translated from com.openrsc.server.plugins.triggers.PlayerLoginTrigger by tools/translate. Do not edit.

use crate::prelude::*;

interface! { pub PlayerLoginTrigger "com.openrsc.server.plugins.triggers.PlayerLoginTrigger" [] }

impl PlayerLoginTrigger {
    pub fn on_player_login<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        match self.find::<for<'b> fn(&'b Obj, &'b Player) -> Later<'b, ()>>(PLAYER_LOGIN_TRIGGER_ON_PLAYER_LOGIN) {
            Some(found) => found(self.obj_ref(), player),
            None => missing("plugins.triggers.PlayerLoginTrigger.onPlayerLogin(com.openrsc.server.model.entity.player.Player)"),
        }
    }
    pub fn block_player_login(&self, player: &Player) -> bool {
        match self.find::<fn(&Obj, &Player) -> bool>(PLAYER_LOGIN_TRIGGER_BLOCK_PLAYER_LOGIN) {
            Some(found) => found(self.obj_ref(), player),
            None => missing("plugins.triggers.PlayerLoginTrigger.blockPlayerLogin(com.openrsc.server.model.entity.player.Player)"),
        }
    }
}
