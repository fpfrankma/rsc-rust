// Translated from com.openrsc.server.plugins.triggers.TakeObjTrigger by tools/translate. Do not edit.

use crate::prelude::*;

interface! { pub TakeObjTrigger "com.openrsc.server.plugins.triggers.TakeObjTrigger" [] }

impl TakeObjTrigger {
    pub fn on_take_obj<'a>(&'a self, player: &'a Player, ground_item: &'a GroundItem) -> Later<'a, ()> {
        match self.find::<for<'b> fn(&'b Obj, &'b Player, &'b GroundItem) -> Later<'b, ()>>(TAKE_OBJ_TRIGGER_ON_TAKE_OBJ) {
            Some(found) => found(self.obj_ref(), player, ground_item),
            None => missing("plugins.triggers.TakeObjTrigger.onTakeObj(com.openrsc.server.model.entity.player.Player,com.openrsc.server.model.entity.GroundItem)"),
        }
    }
    pub fn block_take_obj(&self, player: &Player, ground_item: &GroundItem) -> bool {
        match self.find::<fn(&Obj, &Player, &GroundItem) -> bool>(TAKE_OBJ_TRIGGER_BLOCK_TAKE_OBJ) {
            Some(found) => found(self.obj_ref(), player, ground_item),
            None => missing("plugins.triggers.TakeObjTrigger.blockTakeObj(com.openrsc.server.model.entity.player.Player,com.openrsc.server.model.entity.GroundItem)"),
        }
    }
}
