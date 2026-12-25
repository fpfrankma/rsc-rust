// Translated from com.openrsc.server.plugins.triggers.KillNpcTrigger by tools/translate. Do not edit.

use crate::prelude::*;

interface! { pub KillNpcTrigger "com.openrsc.server.plugins.triggers.KillNpcTrigger" [] }

impl KillNpcTrigger {
    pub fn on_kill_npc<'a>(&'a self, player: &'a Player, npc: &'a Npc) -> Later<'a, ()> {
        match self.find::<for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()>>(KILL_NPC_TRIGGER_ON_KILL_NPC) {
            Some(found) => found(self.obj_ref(), player, npc),
            None => missing("plugins.triggers.KillNpcTrigger.onKillNpc(com.openrsc.server.model.entity.player.Player,com.openrsc.server.model.entity.npc.Npc)"),
        }
    }
    pub fn block_kill_npc(&self, player: &Player, npc: &Npc) -> bool {
        match self.find::<fn(&Obj, &Player, &Npc) -> bool>(KILL_NPC_TRIGGER_BLOCK_KILL_NPC) {
            Some(found) => found(self.obj_ref(), player, npc),
            None => missing("plugins.triggers.KillNpcTrigger.blockKillNpc(com.openrsc.server.model.entity.player.Player,com.openrsc.server.model.entity.npc.Npc)"),
        }
    }
}
