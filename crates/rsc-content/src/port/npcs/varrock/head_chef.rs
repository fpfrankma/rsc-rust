// Translated from com.openrsc.server.plugins.authentic.npcs.varrock.HeadChef by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub HeadChef(HeadChefFields): Obj, "com.openrsc.server.plugins.authentic.npcs.varrock.HeadChef" [TalkNpcTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| HeadChef::of(this).on_talk_npc(player, n);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| HeadChef::of(this).block_talk_npc(player, n);
    }
}

impl HeadChef {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, n, &arr!([s("Hello welcome to the chef's guild"), s("Only accomplished chefs and cooks are allowed in here"), s("Feel free to use any of our facilities")])).await;
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::HEAD_CHEF.id();
    }
}
