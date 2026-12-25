// Translated from com.openrsc.server.plugins.triggers.OpBoundTrigger by tools/translate. Do not edit.

use crate::prelude::*;

interface! { pub OpBoundTrigger "com.openrsc.server.plugins.triggers.OpBoundTrigger" [] }

impl OpBoundTrigger {
    pub fn on_op_bound<'a>(&'a self, player: &'a Player, obj: &'a GameObject, click: Option<i32>) -> Later<'a, ()> {
        match self.find::<for<'b> fn(&'b Obj, &'b Player, &'b GameObject, Option<i32>) -> Later<'b, ()>>(OP_BOUND_TRIGGER_ON_OP_BOUND) {
            Some(found) => found(self.obj_ref(), player, obj, click),
            None => missing("plugins.triggers.OpBoundTrigger.onOpBound(com.openrsc.server.model.entity.player.Player,com.openrsc.server.model.entity.GameObject,java.lang.Integer)"),
        }
    }
    pub fn block_op_bound(&self, player: &Player, obj: &GameObject, click: Option<i32>) -> bool {
        match self.find::<fn(&Obj, &Player, &GameObject, Option<i32>) -> bool>(OP_BOUND_TRIGGER_BLOCK_OP_BOUND) {
            Some(found) => found(self.obj_ref(), player, obj, click),
            None => missing("plugins.triggers.OpBoundTrigger.blockOpBound(com.openrsc.server.model.entity.player.Player,com.openrsc.server.model.entity.GameObject,java.lang.Integer)"),
        }
    }
}
