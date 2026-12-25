// Translated from com.openrsc.server.model.entity.npc.NpcInteraction by tools/translate. Do not edit.

use crate::prelude::*;

java_enum! {
    pub NpcInteraction(NpcInteractionFields) "com.openrsc.server.model.entity.npc.NpcInteraction" [] {
    }
    constants {
        NPC_ATTACK = 0 => |it| it.init();
        NPC_TALK_TO = 1 => |it| it.init();
        NPC_OP = 2 => |it| it.init();
        NPC_USE_ITEM = 3 => |it| it.init();
        NPC_KILL = 4 => |it| it.init();
        NPC_CAST_SPELL = 5 => |it| it.init();
        NPC_GNOMEBALL_OP = 6 => |it| it.init();
    }
}

impl NpcInteraction {
    pub fn init(&self) {
    }
    pub fn set_interactions(npc: &Npc, player: &Player, interaction: NpcInteraction) {
        npc.set_interacting_player(player);
        player.set_interacting_npc(npc);
        npc.set_npc_interaction(interaction);
        player.set_npc_interaction(interaction);
    }
}
