// Translated from com.openrsc.server.plugins.authentic.npcs.lumbridge.Hans by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Hans(HansFields): Obj, "com.openrsc.server.plugins.authentic.npcs.lumbridge.Hans" [TalkNpcTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| Hans::of(this).block_talk_npc(player, n);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| Hans::of(this).on_talk_npc(player, n);
    }
}

impl Hans {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::HANS.id();
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, n, &arr!([s("Hello what are you doing here?")])).await;
            let option: i32 = Functions::multi_3(player, n, &arr!([s("I'm looking for whoever is in charge of this place"), s("I have come to kill everyone in this castle"), s("I don't know. I'm lost. Where am I?")])).await;
            if option == 0 {
                Functions::npcsay(player, n, &arr!([s("Sorry, I don't know where he is right now")])).await;
            } else if option == 1 {
                Functions::npcsay(player, n, &arr!([s("HELP HELP!")])).await;
            } else if option == 2 {
                Functions::npcsay(player, n, &arr!([s("You are in Lumbridge Castle")])).await;
            }
        })
    }
}
