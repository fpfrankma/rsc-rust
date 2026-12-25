// Translated from com.openrsc.server.plugins.authentic.npcs.tutorial.FishingInstructor by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub FishingInstructor(FishingInstructorFields): Obj, "com.openrsc.server.plugins.authentic.npcs.tutorial.FishingInstructor" [TalkNpcTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| FishingInstructor::of(this).on_talk_npc(player, n);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| FishingInstructor::of(this).block_talk_npc(player, n);
    }
}

impl FishingInstructor {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if player.get_cache().has_key(&s("tutorial")) && player.get_cache().get_int(&s("tutorial")) == 40 {
                Functions::say_3(player, n, &arr!([s("Hi are you here to tell me how to catch fish?")])).await;
                Functions::npcsay(player, n, &arr!([s("Yes that's right, you're a smart one"), s("Fishing is a useful skill"), s("You can sell high level fish for lots of money"), s("Or of course you can cook it and eat it to heal yourself"), s("Unfortunately you'll have to start off catching shrimps"), s("Till your fishing level gets higher"), s("you'll need this")])).await;
                player.message(&s("the fishing instructor gives you a somewhat old looking net"));
                Functions::give(player, ItemId::NET.id(), 1);
                Functions::npcsay(player, n, &arr!([s("Go catch some shrimp"), s("left click on that sparkling piece of water"), s("While you have the net in your inventory you might catch some fish")])).await;
                player.get_cache().set(&s("tutorial"), 41);
            } else if player.get_cache().has_key(&s("tutorial")) && player.get_cache().get_int(&s("tutorial")) == 41 {
                Functions::npcsay(player, n, &arr!([s("Left click on that splashing sparkling water"), s("then you can catch some shrimp")])).await;
                if !player.get_carried_items().has_catalog_id_2(ItemId::NET.id(), &Optional::of(&Some(false))) {
                    Functions::say_3(player, n, &arr!([s("I have lost my net")])).await;
                    Functions::npcsay(player, n, &arr!([s("Hmm a good fisherman doesn't lose his net"), s("Ah well heres another one")])).await;
                    Functions::give(player, ItemId::NET.id(), 1);
                }
            } else if player.get_cache().has_key(&s("tutorial")) && player.get_cache().get_int(&s("tutorial")) == 42 {
                Functions::npcsay(player, n, &arr!([s("Well done you can now continue with the tutorial"), s("first You can cook the shrimps on my fire here if you like")])).await;
                player.get_cache().set(&s("tutorial"), 45);
            } else {
                Functions::npcsay(player, n, &arr!([s("Go through the next door to continue with the tutorial now")])).await;
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::FISHING_INSTRUCTOR.id();
    }
}
