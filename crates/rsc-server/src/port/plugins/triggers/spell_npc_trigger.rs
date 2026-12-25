// Translated from com.openrsc.server.plugins.triggers.SpellNpcTrigger by tools/translate. Do not edit.

use crate::prelude::*;

interface! { pub SpellNpcTrigger "com.openrsc.server.plugins.triggers.SpellNpcTrigger" [] }

impl SpellNpcTrigger {
    pub fn on_spell_npc<'a>(&'a self, player: &'a Player, npc: &'a Npc) -> Later<'a, ()> {
        match self.find::<for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()>>(SPELL_NPC_TRIGGER_ON_SPELL_NPC) {
            Some(found) => found(self.obj_ref(), player, npc),
            None => missing("plugins.triggers.SpellNpcTrigger.onSpellNpc(com.openrsc.server.model.entity.player.Player,com.openrsc.server.model.entity.npc.Npc)"),
        }
    }
    pub fn block_spell_npc(&self, player: &Player, npc: &Npc) -> bool {
        match self.find::<fn(&Obj, &Player, &Npc) -> bool>(SPELL_NPC_TRIGGER_BLOCK_SPELL_NPC) {
            Some(found) => found(self.obj_ref(), player, npc),
            None => missing("plugins.triggers.SpellNpcTrigger.blockSpellNpc(com.openrsc.server.model.entity.player.Player,com.openrsc.server.model.entity.npc.Npc)"),
        }
    }
}
