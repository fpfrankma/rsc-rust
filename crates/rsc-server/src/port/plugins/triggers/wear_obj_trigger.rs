// Translated from com.openrsc.server.plugins.triggers.WearObjTrigger by tools/translate. Do not edit.

use crate::prelude::*;

interface! { pub WearObjTrigger "com.openrsc.server.plugins.triggers.WearObjTrigger" [] }

impl WearObjTrigger {
    pub fn on_wear_obj<'a>(&'a self, player: &'a Player, inv_index: Option<i32>, request: &'a EquipRequest) -> Later<'a, ()> {
        match self.find::<for<'b> fn(&'b Obj, &'b Player, Option<i32>, &'b EquipRequest) -> Later<'b, ()>>(WEAR_OBJ_TRIGGER_ON_WEAR_OBJ) {
            Some(found) => found(self.obj_ref(), player, inv_index, request),
            None => missing("plugins.triggers.WearObjTrigger.onWearObj(com.openrsc.server.model.entity.player.Player,java.lang.Integer,com.openrsc.server.model.struct.EquipRequest)"),
        }
    }
    pub fn block_wear_obj(&self, player: &Player, inv_index: Option<i32>, request: &EquipRequest) -> bool {
        match self.find::<fn(&Obj, &Player, Option<i32>, &EquipRequest) -> bool>(WEAR_OBJ_TRIGGER_BLOCK_WEAR_OBJ) {
            Some(found) => found(self.obj_ref(), player, inv_index, request),
            None => missing("plugins.triggers.WearObjTrigger.blockWearObj(com.openrsc.server.model.entity.player.Player,java.lang.Integer,com.openrsc.server.model.struct.EquipRequest)"),
        }
    }
}
