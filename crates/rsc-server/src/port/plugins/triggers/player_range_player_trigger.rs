// Translated from com.openrsc.server.plugins.triggers.PlayerRangePlayerTrigger by tools/translate. Do not edit.

use crate::prelude::*;

interface! { pub PlayerRangePlayerTrigger "com.openrsc.server.plugins.triggers.PlayerRangePlayerTrigger" [] }

impl PlayerRangePlayerTrigger {
    pub fn on_player_range_player<'a>(&'a self, player: &'a Player, affected_mob: &'a Player) -> Later<'a, ()> {
        match self.find::<for<'b> fn(&'b Obj, &'b Player, &'b Player) -> Later<'b, ()>>(PLAYER_RANGE_PLAYER_TRIGGER_ON_PLAYER_RANGE_PLAYER) {
            Some(found) => found(self.obj_ref(), player, affected_mob),
            None => missing("plugins.triggers.PlayerRangePlayerTrigger.onPlayerRangePlayer(com.openrsc.server.model.entity.player.Player,com.openrsc.server.model.entity.player.Player)"),
        }
    }
    pub fn block_player_range_player(&self, player: &Player, affected_mob: &Player) -> bool {
        match self.find::<fn(&Obj, &Player, &Player) -> bool>(PLAYER_RANGE_PLAYER_TRIGGER_BLOCK_PLAYER_RANGE_PLAYER) {
            Some(found) => found(self.obj_ref(), player, affected_mob),
            None => missing("plugins.triggers.PlayerRangePlayerTrigger.blockPlayerRangePlayer(com.openrsc.server.model.entity.player.Player,com.openrsc.server.model.entity.player.Player)"),
        }
    }
}
