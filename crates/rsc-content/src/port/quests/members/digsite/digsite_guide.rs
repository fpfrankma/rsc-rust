// Translated from com.openrsc.server.plugins.authentic.quests.members.digsite.DigsiteGuide by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub DigsiteGuide(DigsiteGuideFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.digsite.DigsiteGuide" [TalkNpcTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| DigsiteGuide::of(this).block_talk_npc(player, n);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| DigsiteGuide::of(this).on_talk_npc(player, n);
    }
}

impl DigsiteGuide {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::DIGSITE_GUIDE.id();
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::DIGSITE_GUIDE.id() {
                Functions::say_3(player, n, &arr!([s("Hello, who are you ?")])).await;
                Functions::npcsay(player, n, &arr!([s("Hello, I am the panning guide"), s("I'm here to teach you how to pan for gold")])).await;
                Functions::say_3(player, n, &arr!([s("Excellent!")])).await;
                Functions::npcsay(player, n, &arr!([s("Let me explain how panning works..."), s("First You need a panning tray"), s("Use the tray in the panning points in the water"), s("Then examine your tray"), s("If you find any gold, take it to the expert"), s("Up in the museum storage facility"), s("He will calculate it's value for you")])).await;
                Functions::say_3(player, n, &arr!([s("Okay thanks")])).await;
            }
        })
    }
}
