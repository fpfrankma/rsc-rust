// Translated from com.openrsc.server.plugins.triggers.UseNpcTrigger by tools/translate. Do not edit.

use crate::prelude::*;

interface! { pub UseNpcTrigger "com.openrsc.server.plugins.triggers.UseNpcTrigger" [] }

impl UseNpcTrigger {
    pub fn on_use_npc<'a>(&'a self, player: &'a Player, npc: &'a Npc, item: &'a Item) -> Later<'a, ()> {
        match self.find::<for<'b> fn(&'b Obj, &'b Player, &'b Npc, &'b Item) -> Later<'b, ()>>(USE_NPC_TRIGGER_ON_USE_NPC) {
            Some(found) => found(self.obj_ref(), player, npc, item),
            None => missing("plugins.triggers.UseNpcTrigger.onUseNpc(com.openrsc.server.model.entity.player.Player,com.openrsc.server.model.entity.npc.Npc,com.openrsc.server.model.container.Item)"),
        }
    }
    pub fn block_use_npc(&self, player: &Player, npc: &Npc, item: &Item) -> bool {
        match self.find::<fn(&Obj, &Player, &Npc, &Item) -> bool>(USE_NPC_TRIGGER_BLOCK_USE_NPC) {
            Some(found) => found(self.obj_ref(), player, npc, item),
            None => missing("plugins.triggers.UseNpcTrigger.blockUseNpc(com.openrsc.server.model.entity.player.Player,com.openrsc.server.model.entity.npc.Npc,com.openrsc.server.model.container.Item)"),
        }
    }
}
