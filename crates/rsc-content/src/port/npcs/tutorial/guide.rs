// Translated from com.openrsc.server.plugins.authentic.npcs.tutorial.Guide by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Guide(GuideFields): Obj, "com.openrsc.server.plugins.authentic.npcs.tutorial.Guide" [TalkNpcTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| Guide::of(this).on_talk_npc(player, n);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| Guide::of(this).block_talk_npc(player, n);
    }
}

impl Guide {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, n, &arr!([s("Welcome to the world of runescape"), s("My job is to help newcomers find their feet here")])).await;
            Functions::say_3(player, n, &arr!([s("Ah good, let's get started")])).await;
            Functions::npcsay(player, n, &arr!([s("when speaking to characters such as myself"), s("Sometimes options will appear in the top left corner of the screen"), s("left click on one of them to continue the conversation")])).await;
            let menu: i32 = Functions::multi_3(player, n, &arr!([s("So what else can you tell me?"), s("What other controls do I have?")])).await;
            if menu != -1 {
                Functions::npcsay(player, n, &arr!([s("I suggest you go through the  door now"), s("There are several guides and advisors on the island"), s("Speak to them"), s("They will teach you about the various aspects of the game")])).await;
                ActionSender::send_box(player, &s("Use the quest history tab at the bottom of the screen to reread things said to you by ingame characters"), false);
                if !player.get_cache().has_key(&s("tutorial")) || player.get_cache().get_int(&s("tutorial")) < 10 {
                    player.get_cache().set(&s("tutorial"), 10);
                }
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::GUIDE_STARTING.id();
    }
}
