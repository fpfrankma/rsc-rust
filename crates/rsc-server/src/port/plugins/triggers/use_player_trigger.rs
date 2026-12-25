// Translated from com.openrsc.server.plugins.triggers.UsePlayerTrigger by tools/translate. Do not edit.

use crate::prelude::*;

interface! { pub UsePlayerTrigger "com.openrsc.server.plugins.triggers.UsePlayerTrigger" [] }

impl UsePlayerTrigger {
    pub fn on_use_player<'a>(&'a self, player: &'a Player, other_player: &'a Player, item: &'a Item) -> Later<'a, ()> {
        match self.find::<for<'b> fn(&'b Obj, &'b Player, &'b Player, &'b Item) -> Later<'b, ()>>(USE_PLAYER_TRIGGER_ON_USE_PLAYER) {
            Some(found) => found(self.obj_ref(), player, other_player, item),
            None => missing("plugins.triggers.UsePlayerTrigger.onUsePlayer(com.openrsc.server.model.entity.player.Player,com.openrsc.server.model.entity.player.Player,com.openrsc.server.model.container.Item)"),
        }
    }
    pub fn block_use_player(&self, player: &Player, other_player: &Player, item: &Item) -> bool {
        match self.find::<fn(&Obj, &Player, &Player, &Item) -> bool>(USE_PLAYER_TRIGGER_BLOCK_USE_PLAYER) {
            Some(found) => found(self.obj_ref(), player, other_player, item),
            None => missing("plugins.triggers.UsePlayerTrigger.blockUsePlayer(com.openrsc.server.model.entity.player.Player,com.openrsc.server.model.entity.player.Player,com.openrsc.server.model.container.Item)"),
        }
    }
}
