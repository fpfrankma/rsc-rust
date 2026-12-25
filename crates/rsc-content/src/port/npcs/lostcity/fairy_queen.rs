// Translated from com.openrsc.server.plugins.authentic.npcs.lostcity.FairyQueen by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub FairyQueen(FairyQueenFields): Obj, "com.openrsc.server.plugins.authentic.npcs.lostcity.FairyQueen" [TalkNpcTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| FairyQueen::of(this).block_talk_npc(player, n);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| FairyQueen::of(this).on_talk_npc(player, n);
    }
}

impl FairyQueen {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::FAIRY_QUEEN.id();
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::FAIRY_QUEEN.id() {
                let menu: i32 = Functions::multi_3(player, n, &arr!([s("How do crops and such survive down here?"), s("What's so good about this place?")])).await;
                if menu == 0 {
                    Functions::say_3(player, n, &arr!([s("Surely they need a bit of sunlight?")])).await;
                    Functions::npcsay(player, n, &arr!([s("Clearly you come from a plane dependant on sunlight"), s("Down here the plants grow in the aura of faerie")])).await;
                } else if menu == 1 {
                    Functions::npcsay(player, n, &arr!([s("Zanaris is a meeting point of cultures"), s("those from many worlds converge here to exchange knowledge and goods")])).await;
                }
            }
        })
    }
}
