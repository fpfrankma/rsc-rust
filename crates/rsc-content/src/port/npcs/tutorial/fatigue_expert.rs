// Translated from com.openrsc.server.plugins.authentic.npcs.tutorial.FatigueExpert by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub FatigueExpert(FatigueExpertFields): Obj, "com.openrsc.server.plugins.authentic.npcs.tutorial.FatigueExpert" [TalkNpcTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| FatigueExpert::of(this).on_talk_npc(player, n);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| FatigueExpert::of(this).block_talk_npc(player, n);
    }
}

impl FatigueExpert {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if player.get_cache().has_key(&s("tutorial")) && player.get_cache().get_int(&s("tutorial")) <= 85 {
                Functions::say_3(player, n, &arr!([s("Hi I'm feeling a little tired after all this learning")])).await;
                Functions::npcsay(player, n, &arr!([s("Yes when you use your skills you will slowly get fatigued"), s("If you look on your stats menu you will see a fatigue stat"), s("When your fatigue reaches 100 percent then you will be very tired"), s("You won't be able to concentrate enough to gain experience in your skills"), s("To reduce your fatigue you will need to go to sleep"), s("Click on the bed to go sleep"), s("Then follow the instructions to wake up"), s("When you have done that talk to me again")])).await;
                player.get_cache().set(&s("tutorial"), 85);
            } else if player.get_cache().has_key(&s("tutorial")) && player.get_cache().get_int(&s("tutorial")) == 86 {
                Functions::npcsay(player, n, &arr!([s("How are you feeling now?")])).await;
                Functions::say_3(player, n, &arr!([s("I feel much better rested now")])).await;
                Functions::npcsay(player, n, &arr!([s("Tell you what, I'll give you this useful sleeping bag"), s("So you can rest anywhere")])).await;
                Functions::give(player, ItemId::SLEEPING_BAG.id(), 1);
                player.message(&s("The expert hands you a sleeping bag"));
                Functions::npcsay(player, n, &arr!([s("This saves you the trouble of finding a bed"), s("but you will need to sleep longer to restore your fatigue fully"), s("You can now go through the next door\"")])).await;
                player.get_cache().set(&s("tutorial"), 90);
            } else {
                Functions::npcsay(player, n, &arr!([s("When you use your skills you will slowly get fatigued"), s("If you look on your stats menu you will see a fatigue stat"), s("When your fatigue reaches 100 percent then you will be very tired"), s("You won't be able to concentrate enough to gain experience in your skills"), s("To reduce your fatigue you can either eat some food or go to sleep"), s("Click on a bed  or sleeping bag to go sleep"), s("Then follow the instructions to wake up"), s("You can now go through the next door\"")])).await;
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::FATIGUE_EXPERT.id();
    }
}
