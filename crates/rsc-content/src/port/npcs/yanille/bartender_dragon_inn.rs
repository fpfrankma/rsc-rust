// Translated from com.openrsc.server.plugins.authentic.npcs.yanille.BartenderDragonInn by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub BartenderDragonInn(BartenderDragonInnFields): Obj, "com.openrsc.server.plugins.authentic.npcs.yanille.BartenderDragonInn" [TalkNpcTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| BartenderDragonInn::of(this).on_talk_npc(player, n);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| BartenderDragonInn::of(this).block_talk_npc(player, n);
    }
}

impl BartenderDragonInn {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::BARTENDER_YANILLE.id() {
                Functions::npcsay(player, n, &arr!([s("What can I get you?")])).await;
                Functions::say_3(player, n, &arr!([s("What's on the menu?")])).await;
                Functions::npcsay(player, n, &arr!([s("Dragon bitter and Greenmans ale")])).await;
                let option: i32 = Functions::multi_3(player, n, &arr!([s("I'll give it a miss I think"), s("I'll try the dragon bitter"), s("Can I have some greenmans ale?")])).await;
                if option == 0 {
                    Functions::npcsay(player, n, &arr!([s("Come back when you're a little thirstier")])).await;
                } else if option == 1 {
                    Functions::npcsay(player, n, &arr!([s("Ok, that'll be two coins")])).await;
                    if Functions::ifheld_3(player, ItemId::COINS.id(), 2) {
                        player.message(&s("You buy a pint of dragon bitter"));
                        Functions::give(player, ItemId::DRAGON_BITTER.id(), 1);
                        player.get_carried_items().remove(&Item::new_int_int(ItemId::COINS.id(), 2));
                    } else {
                        Functions::say_3(player, n, &arr!([s("Oh dear. I don't seem to have enough money")])).await;
                    }
                } else if option == 2 {
                    Functions::npcsay(player, n, &arr!([s("Ok, that'll be ten coins")])).await;
                    if Functions::ifheld_3(player, ItemId::COINS.id(), 10) {
                        player.message(&s("You buy a pint of ale"));
                        Functions::give(player, ItemId::GREENMANS_ALE.id(), 1);
                        player.get_carried_items().remove(&Item::new_int_int(ItemId::COINS.id(), 10));
                    } else {
                        Functions::say_3(player, n, &arr!([s("Oh dear. I don't seem to have enough money")])).await;
                    }
                }
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::BARTENDER_YANILLE.id();
    }
}
