// Translated from com.openrsc.server.plugins.triggers.OpInvTrigger by tools/translate. Do not edit.

use crate::prelude::*;

interface! { pub OpInvTrigger "com.openrsc.server.plugins.triggers.OpInvTrigger" [] }

impl OpInvTrigger {
    pub fn on_op_inv<'a>(&'a self, player: &'a Player, inv_index: Option<i32>, item: &'a Item, command: &'a Str) -> Later<'a, ()> {
        match self.find::<for<'b> fn(&'b Obj, &'b Player, Option<i32>, &'b Item, &'b Str) -> Later<'b, ()>>(OP_INV_TRIGGER_ON_OP_INV) {
            Some(found) => found(self.obj_ref(), player, inv_index, item, command),
            None => missing("plugins.triggers.OpInvTrigger.onOpInv(com.openrsc.server.model.entity.player.Player,java.lang.Integer,com.openrsc.server.model.container.Item,java.lang.String)"),
        }
    }
    pub fn block_op_inv(&self, player: &Player, inv_index: Option<i32>, item: &Item, command: &Str) -> bool {
        match self.find::<fn(&Obj, &Player, Option<i32>, &Item, &Str) -> bool>(OP_INV_TRIGGER_BLOCK_OP_INV) {
            Some(found) => found(self.obj_ref(), player, inv_index, item, command),
            None => missing("plugins.triggers.OpInvTrigger.blockOpInv(com.openrsc.server.model.entity.player.Player,java.lang.Integer,com.openrsc.server.model.container.Item,java.lang.String)"),
        }
    }
}
