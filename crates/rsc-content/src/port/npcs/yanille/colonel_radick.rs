// Translated from com.openrsc.server.plugins.authentic.npcs.yanille.ColonelRadick by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub ColonelRadick(ColonelRadickFields): Obj, "com.openrsc.server.plugins.authentic.npcs.yanille.ColonelRadick" [TalkNpcTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| ColonelRadick::of(this).block_talk_npc(player, n);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| ColonelRadick::of(this).on_talk_npc(player, n);
    }
}

impl ColonelRadick {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::COLONEL_RADICK.id();
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::COLONEL_RADICK.id() {
                Functions::npcsay(player, n, &arr!([s("Who goes there?"), s("friend or foe?")])).await;
                let menu: i32 = Functions::multi_4(player, n, false, &arr!([s("Friend"), s("foe"), s("Why's this town so heavily defended?")])).await;
                if menu == 0 {
                    Functions::say_3(player, n, &arr!([s("Friend")])).await;
                    Functions::npcsay(player, n, &arr!([s("Ok good to hear it")])).await;
                } else if menu == 1 {
                    Functions::say_3(player, n, &arr!([s("Foe")])).await;
                    Functions::npcsay(player, n, &arr!([s("Oh righty")])).await;
                    n.start_combat(player);
                } else if menu == 2 {
                    Functions::say_3(player, n, &arr!([s("Why's this town so heavily defended?")])).await;
                    Functions::npcsay(player, n, &arr!([s("Yanille is on the southwest border of Kandarin"), s("Beyond here you go into the feldip hills"), s("Which is major ogre teritory"), s("Our job is to defend Yanille from the ogres")])).await;
                }
            }
        })
    }
}
