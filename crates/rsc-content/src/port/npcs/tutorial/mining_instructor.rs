// Translated from com.openrsc.server.plugins.authentic.npcs.tutorial.MiningInstructor by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub MiningInstructor(MiningInstructorFields): Obj, "com.openrsc.server.plugins.authentic.npcs.tutorial.MiningInstructor" [TalkNpcTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| MiningInstructor::of(this).on_talk_npc(player, n);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| MiningInstructor::of(this).block_talk_npc(player, n);
    }
}

impl MiningInstructor {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if player.get_cache().has_key(&s("tutorial")) && player.get_cache().get_int(&s("tutorial")) == 45 {
                Functions::say_3(player, n, &arr!([s("Good day to you")])).await;
                Functions::npcsay(player, n, &arr!([s("hello I'm a veteran miner!"), s("I'm here to show you how to mine"), s("If you want to quickly find out what is in a rock you can prospect it"), s("right click on this rock here"), s("And select prospect")])).await;
                player.get_cache().set(&s("tutorial"), 49);
            } else if player.get_cache().has_key(&s("tutorial")) && player.get_cache().get_int(&s("tutorial")) == 49 {
                Functions::say_3(player, n, &arr!([s("Hello again")])).await;
                Functions::npcsay(player, n, &arr!([s("You haven't prospected that rock yet"), s("Right click on it and select prospect")])).await;
            } else if player.get_cache().has_key(&s("tutorial")) && player.get_cache().get_int(&s("tutorial")) == 50 {
                Functions::say_3(player, n, &arr!([s("There's tin ore in that rock")])).await;
                Functions::npcsay(player, n, &arr!([s("Yes, thats what's in there"), s("Ok you need to get that tin out of the rock"), s("First of all you need a pick"), s("And here we have a pick")])).await;
                Functions::mes(&arr!([s("The instructor somehow produces a large pickaxe from inside his jacket")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("The instructor gives you the pickaxe")]));
                Functions::delay_1(3).await;
                Functions::give(player, ItemId::BRONZE_PICKAXE.id(), 1);
                Functions::npcsay(player, n, &arr!([s("Now hit those rocks")])).await;
                player.get_cache().set(&s("tutorial"), 51);
            } else if player.get_cache().has_key(&s("tutorial")) && player.get_cache().get_int(&s("tutorial")) == 51 {
                if !player.get_carried_items().has_catalog_id_2(ItemId::BRONZE_PICKAXE.id(), &Optional::of(&Some(false))) {
                    Functions::say_3(player, n, &arr!([s("I have lost my pickaxe")])).await;
                    Functions::mes(&arr!([s("The instructor somehow produces a large pickaxe from inside his jacket")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("The instructor gives you the pickaxe")]));
                    Functions::delay_1(3).await;
                    Functions::give(player, ItemId::BRONZE_PICKAXE.id(), 1);
                }
                Functions::npcsay(player, n, &arr!([s("to mine a rock just left click on it"), s("If you have a pickaxe in your inventory you might get some ore")])).await;
            } else if player.get_cache().has_key(&s("tutorial")) && player.get_cache().get_int(&s("tutorial")) >= 52 {
                if player.get_cache().get_int(&s("tutorial")) == 52 {
                    Functions::npcsay(player, n, &arr!([s("very good")])).await;
                }
                Functions::npcsay(player, n, &arr!([s("If at a later date you find a rock with copper ore"), s("You can take the copper ore and tin ore to a furnace"), s("use them on the furnace to make bronze bars"), s("which you can then either sell"), s("or use on anvils with a hammer"), s("To make weapons"), s("as your mining and smithing levels grow"), s("you will be able to mine various exciting new metals"), s("now go through the next door to speak to the bankers")])).await;
                if player.get_cache().get_int(&s("tutorial")) == 52 {
                    player.get_cache().set(&s("tutorial"), 55);
                }
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::MINING_INSTRUCTOR.id();
    }
}
