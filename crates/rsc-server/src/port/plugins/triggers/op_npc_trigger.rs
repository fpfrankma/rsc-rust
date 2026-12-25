// Translated from com.openrsc.server.plugins.triggers.OpNpcTrigger by tools/translate. Do not edit.

use crate::prelude::*;

interface! { pub OpNpcTrigger "com.openrsc.server.plugins.triggers.OpNpcTrigger" [] }

impl OpNpcTrigger {
    pub fn on_op_npc<'a>(&'a self, player: &'a Player, npc: &'a Npc, command: &'a Str) -> Later<'a, ()> {
        match self.find::<for<'b> fn(&'b Obj, &'b Player, &'b Npc, &'b Str) -> Later<'b, ()>>(OP_NPC_TRIGGER_ON_OP_NPC) {
            Some(found) => found(self.obj_ref(), player, npc, command),
            None => missing("plugins.triggers.OpNpcTrigger.onOpNpc(com.openrsc.server.model.entity.player.Player,com.openrsc.server.model.entity.npc.Npc,java.lang.String)"),
        }
    }
    pub fn block_op_npc(&self, player: &Player, npc: &Npc, command: &Str) -> bool {
        match self.find::<fn(&Obj, &Player, &Npc, &Str) -> bool>(OP_NPC_TRIGGER_BLOCK_OP_NPC) {
            Some(found) => found(self.obj_ref(), player, npc, command),
            None => missing("plugins.triggers.OpNpcTrigger.blockOpNpc(com.openrsc.server.model.entity.player.Player,com.openrsc.server.model.entity.npc.Npc,java.lang.String)"),
        }
    }
}
