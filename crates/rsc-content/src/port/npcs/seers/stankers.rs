// Translated from com.openrsc.server.plugins.authentic.npcs.seers.Stankers by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Stankers(StankersFields): Obj, "com.openrsc.server.plugins.authentic.npcs.seers.Stankers" [TalkNpcTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| Stankers::of(this).on_talk_npc(player, n);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| Stankers::of(this).block_talk_npc(player, n);
    }
}

impl Stankers {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::STANKERS.id() {
                Functions::npcsay(player, n, &arr!([s("Hello bold adventurer")])).await;
                let menu: i32 = Functions::multi_3(player, n, &arr!([s("Are these your trucks?"), s("Hello Mr Stankers")])).await;
                if menu == 0 {
                    Functions::npcsay(player, n, &arr!([s("Yes, I use them to transport coal over the river"), s("I will let other people use them too"), s("I'm a nice person like that"), s("Just put coal in a truck and I'll move it down to my depot over the river")])).await;
                } else if menu == 1 {
                    Functions::npcsay(player, n, &arr!([s("Would you like a poison chalice?")])).await;
                    let sub_menu: i32 = Functions::multi_4(player, n, false, &arr!([s("Yes please"), s("what's a poison chalice?"), s("no thankyou")])).await;
                    if sub_menu == 0 {
                        Functions::say_3(player, n, &arr!([s("Yes please")])).await;
                        player.message(&s("Stankers hands you a glass of strangely coloured liquid"));
                        Functions::give(player, ItemId::POISON_CHALICE.id(), 1);
                    } else if sub_menu == 1 {
                        Functions::say_3(player, n, &arr!([s("What's a poison chalice?")])).await;
                        Functions::npcsay(player, n, &arr!([s("It's an exciting drink I've invented"), s("I don't know what it tastes like"), s("I haven't tried it myself")])).await;
                    } else if sub_menu == 2 {
                        Functions::say_3(player, n, &arr!([s("No thankyou")])).await;
                    }
                }
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::STANKERS.id();
    }
}
