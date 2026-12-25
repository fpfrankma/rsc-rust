// Translated from com.openrsc.server.plugins.authentic.npcs.ardougne.east.BartenderFlyingHorseInn by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub BartenderFlyingHorseInn(BartenderFlyingHorseInnFields): Obj, "com.openrsc.server.plugins.authentic.npcs.ardougne.east.BartenderFlyingHorseInn" [TalkNpcTrigger] {
        bartender: i32,
    }
    methods {
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| BartenderFlyingHorseInn::of(this).block_talk_npc(player, n);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| BartenderFlyingHorseInn::of(this).on_talk_npc(player, n);
    }
}

impl BartenderFlyingHorseInn {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        self.f().bartender.set(NpcId::BARTENDER_ARDOUGNE.id());
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == self.f().bartender.get();
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == self.f().bartender.get() {
                Functions::npcsay(player, n, &arr!([s("Would you like to buy a drink?")])).await;
                Functions::say_3(player, n, &arr!([s("What do you serve?")])).await;
                Functions::npcsay(player, n, &arr!([s("Beer")])).await;
                let menu: i32 = Functions::multi_3(player, n, &arr!([s("I'll have a beer then"), s("I'll not have anything then")])).await;
                if menu == 0 {
                    Functions::npcsay(player, n, &arr!([s("Ok, that'll be two coins")])).await;
                    if Functions::ifheld_3(player, ItemId::COINS.id(), 2) {
                        player.get_carried_items().remove(&Item::new_int_int(ItemId::COINS.id(), 2));
                        Functions::give(player, ItemId::BEER.id(), 1);
                        player.message(&s("You buy a pint of beer"));
                    } else {
                        Functions::say_3(player, n, &arr!([s("Oh dear. I don't seem to have enough money")])).await;
                    }
                }
            }
        })
    }
}
