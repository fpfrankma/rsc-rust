// Translated from com.openrsc.server.plugins.authentic.npcs.rimmington.MasterCrafter by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub MasterCrafter(MasterCrafterFields): Obj, "com.openrsc.server.plugins.authentic.npcs.rimmington.MasterCrafter" [TalkNpcTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| MasterCrafter::of(this).on_talk_npc(player, n);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| MasterCrafter::of(this).block_talk_npc(player, n);
    }
}

impl MasterCrafter {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::MASTER_CRAFTER.id() {
                Functions::npcsay(player, n, &arr!([s("Hello welcome to the Crafter's guild"), s("Accomplished crafters from all over the land come here"), s("All to use our top notch workshops")])).await;
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::MASTER_CRAFTER.id();
    }
}
