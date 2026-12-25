// Translated from com.openrsc.server.plugins.triggers.DropObjTrigger by tools/translate. Do not edit.

use crate::prelude::*;

interface! { pub DropObjTrigger "com.openrsc.server.plugins.triggers.DropObjTrigger" [] }

impl DropObjTrigger {
    pub fn on_drop_obj<'a>(&'a self, player: &'a Player, inv_index: Option<i32>, item: &'a Item, from_inventory: Option<bool>) -> Later<'a, ()> {
        match self.find::<for<'b> fn(&'b Obj, &'b Player, Option<i32>, &'b Item, Option<bool>) -> Later<'b, ()>>(DROP_OBJ_TRIGGER_ON_DROP_OBJ) {
            Some(found) => found(self.obj_ref(), player, inv_index, item, from_inventory),
            None => missing("plugins.triggers.DropObjTrigger.onDropObj(com.openrsc.server.model.entity.player.Player,java.lang.Integer,com.openrsc.server.model.container.Item,java.lang.Boolean)"),
        }
    }
    pub fn block_drop_obj(&self, player: &Player, inv_index: Option<i32>, item: &Item, from_inventory: Option<bool>) -> bool {
        match self.find::<fn(&Obj, &Player, Option<i32>, &Item, Option<bool>) -> bool>(DROP_OBJ_TRIGGER_BLOCK_DROP_OBJ) {
            Some(found) => found(self.obj_ref(), player, inv_index, item, from_inventory),
            None => missing("plugins.triggers.DropObjTrigger.blockDropObj(com.openrsc.server.model.entity.player.Player,java.lang.Integer,com.openrsc.server.model.container.Item,java.lang.Boolean)"),
        }
    }
}
