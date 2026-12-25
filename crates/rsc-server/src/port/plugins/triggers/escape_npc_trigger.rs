// Translated from com.openrsc.server.plugins.triggers.EscapeNpcTrigger by tools/translate. Do not edit.

use crate::prelude::*;

interface! { pub EscapeNpcTrigger "com.openrsc.server.plugins.triggers.EscapeNpcTrigger" [] }

impl EscapeNpcTrigger {
    pub fn on_escape_npc<'a>(&'a self, player: &'a Player, npc: &'a Npc) -> Later<'a, ()> {
        match self.find::<for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()>>(ESCAPE_NPC_TRIGGER_ON_ESCAPE_NPC) {
            Some(found) => found(self.obj_ref(), player, npc),
            None => missing("plugins.triggers.EscapeNpcTrigger.onEscapeNpc(com.openrsc.server.model.entity.player.Player,com.openrsc.server.model.entity.npc.Npc)"),
        }
    }
    pub fn block_escape_npc(&self, player: &Player, npc: &Npc) -> bool {
        match self.find::<fn(&Obj, &Player, &Npc) -> bool>(ESCAPE_NPC_TRIGGER_BLOCK_ESCAPE_NPC) {
            Some(found) => found(self.obj_ref(), player, npc),
            None => missing("plugins.triggers.EscapeNpcTrigger.blockEscapeNpc(com.openrsc.server.model.entity.player.Player,com.openrsc.server.model.entity.npc.Npc)"),
        }
    }
}
