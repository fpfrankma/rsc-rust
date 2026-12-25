// Translated from com.openrsc.server.plugins.authentic.npcs.yanille.SigbertTheAdventurer by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub SigbertTheAdventurer(SigbertTheAdventurerFields): Obj, "com.openrsc.server.plugins.authentic.npcs.yanille.SigbertTheAdventurer" [TalkNpcTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| SigbertTheAdventurer::of(this).block_talk_npc(player, n);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| SigbertTheAdventurer::of(this).on_talk_npc(player, n);
    }
}

impl SigbertTheAdventurer {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::SIGBERT_THE_ADVENTURER.id();
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::SIGBERT_THE_ADVENTURER.id() {
                Functions::npcsay(player, n, &arr!([s("I'd be very careful going up there friend")])).await;
                let menu: i32 = Functions::multi_3(player, n, &arr!([s("Why what's up there?"), s("Fear not I am very strong")])).await;
                if menu == 0 {
                    Functions::npcsay(player, n, &arr!([s("Salarin the twisted"), s("One of Kanadarin's most dangerous chaos druids"), s("I tried to take him on and then suddenly felt immensly week"), s("I here he's susceptable to attacks from the mind"), s("However I have no idea what that means"), s("So it's not much help to me")])).await;
                } else if menu == 1 {
                    Functions::npcsay(player, n, &arr!([s("You might find you are not so strong shortly")])).await;
                }
            }
        })
    }
}
