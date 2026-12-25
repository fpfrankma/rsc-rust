// Translated from com.openrsc.server.plugins.triggers.UseBoundTrigger by tools/translate. Do not edit.

use crate::prelude::*;

interface! { pub UseBoundTrigger "com.openrsc.server.plugins.triggers.UseBoundTrigger" [] }

impl UseBoundTrigger {
    pub fn on_use_bound<'a>(&'a self, player: &'a Player, game_object: &'a GameObject, item: &'a Item) -> Later<'a, ()> {
        match self.find::<for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Item) -> Later<'b, ()>>(USE_BOUND_TRIGGER_ON_USE_BOUND) {
            Some(found) => found(self.obj_ref(), player, game_object, item),
            None => missing("plugins.triggers.UseBoundTrigger.onUseBound(com.openrsc.server.model.entity.player.Player,com.openrsc.server.model.entity.GameObject,com.openrsc.server.model.container.Item)"),
        }
    }
    pub fn block_use_bound(&self, player: &Player, game_object: &GameObject, item: &Item) -> bool {
        match self.find::<fn(&Obj, &Player, &GameObject, &Item) -> bool>(USE_BOUND_TRIGGER_BLOCK_USE_BOUND) {
            Some(found) => found(self.obj_ref(), player, game_object, item),
            None => missing("plugins.triggers.UseBoundTrigger.blockUseBound(com.openrsc.server.model.entity.player.Player,com.openrsc.server.model.entity.GameObject,com.openrsc.server.model.container.Item)"),
        }
    }
}
