// Translated from com.openrsc.server.plugins.authentic.npcs.entrana.Silicius by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Silicius(SiliciusFields): Obj, "com.openrsc.server.plugins.authentic.npcs.entrana.Silicius" [TalkNpcTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| Silicius::of(this).on_talk_npc(player, n);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| Silicius::of(this).block_talk_npc(player, n);
    }
}

impl Silicius {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::SILICIUS.id() {
                Functions::npcsay(player, n, &arr!([s("The monks of Entrana are always in need of vials"), s("You can help us by making vials in this very room"), s("If you do, I will automatically trade you bank notes for them")])).await;
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::SILICIUS.id();
    }
}
