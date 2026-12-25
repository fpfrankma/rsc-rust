// Translated from com.openrsc.server.plugins.authentic.npcs.ardougne.east.Gunnjorn by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Gunnjorn(GunnjornFields): Obj, "com.openrsc.server.plugins.authentic.npcs.ardougne.east.Gunnjorn" [TalkNpcTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| Gunnjorn::of(this).block_talk_npc(player, n);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| Gunnjorn::of(this).on_talk_npc(player, n);
    }
}

impl Gunnjorn {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::GUNNJORN.id();
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() != NpcId::GUNNJORN.id() {
                return;
            }
            RuneScript::npcsay(&arr!([s("Haha welcome to my obstacle course"), s("Have fun, but remember this isn't a child's playground"), s("People have died here"), s("The best way to train"), s("Is to go round the course in a clockwise direction")])).await;
        })
    }
}
