// Translated from com.openrsc.server.plugins.triggers.AttackNpcTrigger by tools/translate. Do not edit.

use crate::prelude::*;

interface! { pub AttackNpcTrigger "com.openrsc.server.plugins.triggers.AttackNpcTrigger" [] }

impl AttackNpcTrigger {
    pub fn on_attack_npc<'a>(&'a self, player: &'a Player, affectedmob: &'a Npc) -> Later<'a, ()> {
        match self.find::<for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()>>(ATTACK_NPC_TRIGGER_ON_ATTACK_NPC) {
            Some(found) => found(self.obj_ref(), player, affectedmob),
            None => missing("plugins.triggers.AttackNpcTrigger.onAttackNpc(com.openrsc.server.model.entity.player.Player,com.openrsc.server.model.entity.npc.Npc)"),
        }
    }
    pub fn block_attack_npc(&self, player: &Player, affectedmob: &Npc) -> bool {
        match self.find::<fn(&Obj, &Player, &Npc) -> bool>(ATTACK_NPC_TRIGGER_BLOCK_ATTACK_NPC) {
            Some(found) => found(self.obj_ref(), player, affectedmob),
            None => missing("plugins.triggers.AttackNpcTrigger.blockAttackNpc(com.openrsc.server.model.entity.player.Player,com.openrsc.server.model.entity.npc.Npc)"),
        }
    }
}
