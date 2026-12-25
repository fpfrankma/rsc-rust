// Translated from com.openrsc.server.plugins.triggers.PlayerRangeNpcTrigger by tools/translate. Do not edit.

use crate::prelude::*;

interface! { pub PlayerRangeNpcTrigger "com.openrsc.server.plugins.triggers.PlayerRangeNpcTrigger" [] }

impl PlayerRangeNpcTrigger {
    pub fn on_player_range_npc<'a>(&'a self, player: &'a Player, npc: &'a Npc) -> Later<'a, ()> {
        match self.find::<for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()>>(PLAYER_RANGE_NPC_TRIGGER_ON_PLAYER_RANGE_NPC) {
            Some(found) => found(self.obj_ref(), player, npc),
            None => missing("plugins.triggers.PlayerRangeNpcTrigger.onPlayerRangeNpc(com.openrsc.server.model.entity.player.Player,com.openrsc.server.model.entity.npc.Npc)"),
        }
    }
    pub fn block_player_range_npc(&self, player: &Player, npc: &Npc) -> bool {
        match self.find::<fn(&Obj, &Player, &Npc) -> bool>(PLAYER_RANGE_NPC_TRIGGER_BLOCK_PLAYER_RANGE_NPC) {
            Some(found) => found(self.obj_ref(), player, npc),
            None => missing("plugins.triggers.PlayerRangeNpcTrigger.blockPlayerRangeNpc(com.openrsc.server.model.entity.player.Player,com.openrsc.server.model.entity.npc.Npc)"),
        }
    }
}
