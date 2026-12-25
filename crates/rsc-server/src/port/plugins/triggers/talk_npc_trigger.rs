// Translated from com.openrsc.server.plugins.triggers.TalkNpcTrigger by tools/translate. Do not edit.

use crate::prelude::*;

interface! { pub TalkNpcTrigger "com.openrsc.server.plugins.triggers.TalkNpcTrigger" [] }

impl TalkNpcTrigger {
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, npc: &'a Npc) -> Later<'a, ()> {
        match self.find::<for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()>>(TALK_NPC_TRIGGER_ON_TALK_NPC) {
            Some(found) => found(self.obj_ref(), player, npc),
            None => missing("plugins.triggers.TalkNpcTrigger.onTalkNpc(com.openrsc.server.model.entity.player.Player,com.openrsc.server.model.entity.npc.Npc)"),
        }
    }
    pub fn block_talk_npc(&self, player: &Player, npc: &Npc) -> bool {
        match self.find::<fn(&Obj, &Player, &Npc) -> bool>(TALK_NPC_TRIGGER_BLOCK_TALK_NPC) {
            Some(found) => found(self.obj_ref(), player, npc),
            None => missing("plugins.triggers.TalkNpcTrigger.blockTalkNpc(com.openrsc.server.model.entity.player.Player,com.openrsc.server.model.entity.npc.Npc)"),
        }
    }
}
