// Translated from com.openrsc.server.plugins.authentic.npcs.shilo.Kaleb by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Kaleb(KalebFields): Obj, "com.openrsc.server.plugins.authentic.npcs.shilo.Kaleb" [TalkNpcTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| Kaleb::of(this).on_talk_npc(player, n);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| Kaleb::of(this).block_talk_npc(player, n);
    }
}

impl Kaleb {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::KALEB.id() {
                Functions::say_3(player, n, &arr!([s("Hello.")])).await;
                Functions::npcsay(player, n, &arr!([s("Hello Bwana,"), s("What can I do for you today?")])).await;
                let menu: i32 = Functions::multi_4(player, n, false, &arr!([s("Can you tell me a bit about this place?"), s("Buy some wine : 1 Gold."), s("Buy some Beer: 2 Gold."), s("Buy a nights rest: 35 Gold"), s("Buy a pack of 5 Dorm tickets: 175 Gold")])).await;
                if menu == 0 {
                    Functions::say_3(player, n, &arr!([s("Can you tell me a bit about this place?")])).await;
                    Functions::npcsay(player, n, &arr!([s("Of course Bwana, you look like a traveler!")])).await;
                    Functions::say_3(player, n, &arr!([s("Yes I am actually!")])).await;
                    Functions::npcsay(player, n, &arr!([s("Well, I am a traveller myself, and I have set up this hostel"), s("for adventurers and travellers who are weary from their journey"), s("There is a dormitory upstairs if you are tired, it costs 35 gold"), s("pieces which covers the costs of laundry and cleaning.")])).await;
                } else if menu == 1 {
                    Functions::npcsay(player, n, &arr!([player.get_text(&s("KalebVeryGood"))])).await;
                    if Functions::ifheld_3(player, ItemId::COINS.id(), 1) {
                        player.get_carried_items().remove(&Item::new(ItemId::COINS.id()));
                        Functions::give(player, ItemId::WINE.id(), 1);
                        player.message(&s("You purchase a jug of wine."));
                    } else {
                        Functions::npcsay(player, n, &arr!([s("Sorry Bwana, you don't have enough money.")])).await;
                    }
                } else if menu == 2 {
                    Functions::npcsay(player, n, &arr!([player.get_text(&s("KalebVeryGood"))])).await;
                    if Functions::ifheld_3(player, ItemId::COINS.id(), 2) {
                        player.get_carried_items().remove(&Item::new_int_int(ItemId::COINS.id(), 2));
                        Functions::give(player, ItemId::BEER.id(), 1);
                        player.message(&s("You purchase a frothy glass of beer."));
                    } else {
                        Functions::npcsay(player, n, &arr!([s("Sorry Bwana, you don't have enough money.")])).await;
                    }
                } else if menu == 3 {
                    Functions::npcsay(player, n, &arr!([player.get_text(&s("KalebVeryGood"))])).await;
                    if Functions::ifheld_3(player, ItemId::COINS.id(), 35) {
                        player.get_carried_items().remove(&Item::new_int_int(ItemId::COINS.id(), 35));
                        Functions::give(player, ItemId::PARAMAYA_REST_TICKET.id(), 1);
                        player.message(&s("You purchase a ticket to access the dormitory."));
                    } else {
                        Functions::npcsay(player, n, &arr!([s("Sorry Bwana, you don't have enough money.")])).await;
                    }
                } else if menu == 5 {
                    Functions::npcsay(player, n, &arr!([player.get_text(&s("KalebVeryGood"))])).await;
                    if Functions::ifheld_3(player, ItemId::COINS.id(), 175) {
                        player.get_carried_items().remove(&Item::new_int_int(ItemId::COINS.id(), 175));
                        Functions::give(player, ItemId::PARAMAYA_REST_TICKET.id(), 5);
                        player.message(&s("You purchase 5 tickets to access the dormitory."));
                    } else {
                        Functions::npcsay(player, n, &arr!([s("Sorry Bwana, you don't have enough money.")])).await;
                    }
                }
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::KALEB.id();
    }
}
