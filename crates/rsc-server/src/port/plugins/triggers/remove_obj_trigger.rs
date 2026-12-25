// Translated from com.openrsc.server.plugins.triggers.RemoveObjTrigger by tools/translate. Do not edit.

use crate::prelude::*;

interface! { pub RemoveObjTrigger "com.openrsc.server.plugins.triggers.RemoveObjTrigger" [] }

impl RemoveObjTrigger {
    pub fn on_remove_obj<'a>(&'a self, player: &'a Player, inv_index: Option<i32>, request: &'a UnequipRequest) -> Later<'a, ()> {
        match self.find::<for<'b> fn(&'b Obj, &'b Player, Option<i32>, &'b UnequipRequest) -> Later<'b, ()>>(REMOVE_OBJ_TRIGGER_ON_REMOVE_OBJ) {
            Some(found) => found(self.obj_ref(), player, inv_index, request),
            None => missing("plugins.triggers.RemoveObjTrigger.onRemoveObj(com.openrsc.server.model.entity.player.Player,java.lang.Integer,com.openrsc.server.model.struct.UnequipRequest)"),
        }
    }
    pub fn block_remove_obj(&self, player: &Player, inv_index: Option<i32>, request: &UnequipRequest) -> bool {
        match self.find::<fn(&Obj, &Player, Option<i32>, &UnequipRequest) -> bool>(REMOVE_OBJ_TRIGGER_BLOCK_REMOVE_OBJ) {
            Some(found) => found(self.obj_ref(), player, inv_index, request),
            None => missing("plugins.triggers.RemoveObjTrigger.blockRemoveObj(com.openrsc.server.model.entity.player.Player,java.lang.Integer,com.openrsc.server.model.struct.UnequipRequest)"),
        }
    }
}
