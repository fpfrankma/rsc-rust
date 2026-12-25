// Translated from com.openrsc.server.plugins.triggers.UseObjTrigger by tools/translate. Do not edit.

use crate::prelude::*;

interface! { pub UseObjTrigger "com.openrsc.server.plugins.triggers.UseObjTrigger" [] }

impl UseObjTrigger {
    pub fn on_use_obj<'a>(&'a self, player: &'a Player, item: &'a GroundItem, my_item: &'a Item) -> Later<'a, ()> {
        match self.find::<for<'b> fn(&'b Obj, &'b Player, &'b GroundItem, &'b Item) -> Later<'b, ()>>(USE_OBJ_TRIGGER_ON_USE_OBJ) {
            Some(found) => found(self.obj_ref(), player, item, my_item),
            None => missing("plugins.triggers.UseObjTrigger.onUseObj(com.openrsc.server.model.entity.player.Player,com.openrsc.server.model.entity.GroundItem,com.openrsc.server.model.container.Item)"),
        }
    }
    pub fn block_use_obj(&self, player: &Player, item: &GroundItem, my_item: &Item) -> bool {
        match self.find::<fn(&Obj, &Player, &GroundItem, &Item) -> bool>(USE_OBJ_TRIGGER_BLOCK_USE_OBJ) {
            Some(found) => found(self.obj_ref(), player, item, my_item),
            None => missing("plugins.triggers.UseObjTrigger.blockUseObj(com.openrsc.server.model.entity.player.Player,com.openrsc.server.model.entity.GroundItem,com.openrsc.server.model.container.Item)"),
        }
    }
}
