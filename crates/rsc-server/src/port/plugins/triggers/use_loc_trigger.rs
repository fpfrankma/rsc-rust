// Translated from com.openrsc.server.plugins.triggers.UseLocTrigger by tools/translate. Do not edit.

use crate::prelude::*;

interface! { pub UseLocTrigger "com.openrsc.server.plugins.triggers.UseLocTrigger" [] }

impl UseLocTrigger {
    pub fn on_use_loc<'a>(&'a self, player: &'a Player, game_object: &'a GameObject, item: &'a Item) -> Later<'a, ()> {
        match self.find::<for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Item) -> Later<'b, ()>>(USE_LOC_TRIGGER_ON_USE_LOC) {
            Some(found) => found(self.obj_ref(), player, game_object, item),
            None => missing("plugins.triggers.UseLocTrigger.onUseLoc(com.openrsc.server.model.entity.player.Player,com.openrsc.server.model.entity.GameObject,com.openrsc.server.model.container.Item)"),
        }
    }
    pub fn block_use_loc(&self, player: &Player, game_object: &GameObject, item: &Item) -> bool {
        match self.find::<fn(&Obj, &Player, &GameObject, &Item) -> bool>(USE_LOC_TRIGGER_BLOCK_USE_LOC) {
            Some(found) => found(self.obj_ref(), player, game_object, item),
            None => missing("plugins.triggers.UseLocTrigger.blockUseLoc(com.openrsc.server.model.entity.player.Player,com.openrsc.server.model.entity.GameObject,com.openrsc.server.model.container.Item)"),
        }
    }
}
