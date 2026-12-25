// Translated from com.openrsc.server.plugins.triggers.OpLocTrigger by tools/translate. Do not edit.

use crate::prelude::*;

interface! { pub OpLocTrigger "com.openrsc.server.plugins.triggers.OpLocTrigger" [] }

impl OpLocTrigger {
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        match self.find::<for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()>>(OP_LOC_TRIGGER_ON_OP_LOC) {
            Some(found) => found(self.obj_ref(), player, obj, command),
            None => missing("plugins.triggers.OpLocTrigger.onOpLoc(com.openrsc.server.model.entity.player.Player,com.openrsc.server.model.entity.GameObject,java.lang.String)"),
        }
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        match self.find::<fn(&Obj, &Player, &GameObject, &Str) -> bool>(OP_LOC_TRIGGER_BLOCK_OP_LOC) {
            Some(found) => found(self.obj_ref(), player, obj, command),
            None => missing("plugins.triggers.OpLocTrigger.blockOpLoc(com.openrsc.server.model.entity.player.Player,com.openrsc.server.model.entity.GameObject,java.lang.String)"),
        }
    }
}
