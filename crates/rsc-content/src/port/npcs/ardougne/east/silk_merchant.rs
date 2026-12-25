// Translated from com.openrsc.server.plugins.authentic.npcs.ardougne.east.SilkMerchant by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub SilkMerchant(SilkMerchantFields): Obj, "com.openrsc.server.plugins.authentic.npcs.ardougne.east.SilkMerchant" [TalkNpcTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| SilkMerchant::of(this).on_talk_npc(player, n);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| SilkMerchant::of(this).block_talk_npc(player, n);
    }
}

impl SilkMerchant {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if player.get_cache().has_key(&s("silkStolen")) && Instant::now().get_epoch_second() < player.get_cache().get_long(&s("silkStolen")) + 1200 {
                Functions::npcsay(player, n, &arr!([s("Do you really think I'm going to buy something"), s("That you have just stolen from me"), s("guards guards")])).await;
                let attacker: Npc = Functions::ifnearvisnpc(player, NpcId::GUARD_ARDOUGNE.id(), 5);
                if !attacker.is_null() {
                    attacker.set_chasing(player);
                }
            } else if player.get_carried_items().has_catalog_id_2(ItemId::SILK.id(), &Optional::of(&Some(false))) {
                Functions::say_3(player, n, &arr!([s("Hello I have some fine silk from Al Kharid to sell to you")])).await;
                Functions::npcsay(player, n, &arr!([s("Ah I may be intersted in that"), s("What sort of price were you looking at per piece of silk?")])).await;
                let menu: i32 = Functions::multi_3(player, n, &arr!([s("20 coins"), s("80 coins"), s("120 coins"), s("200 coins")])).await;
                if menu == 0 {
                    Functions::npcsay(player, n, &arr!([s("Ok that suits me")])).await;
                    if player.get_carried_items().remove(&Item::new(ItemId::SILK.id())) != -1 {
                        Functions::give(player, ItemId::COINS.id(), 20);
                    }
                } else if menu == 1 {
                    Functions::npcsay(player, n, &arr!([s("80 coins that's a bit steep"), s("How about 40 coins")])).await;
                    let reply2: i32 = Functions::multi_3(player, n, &arr!([s("Ok 40 sounds good"), s("50 and that's my final price"), s("No that is not enough")])).await;
                    if reply2 == 0 {
                        if player.get_carried_items().remove(&Item::new(ItemId::SILK.id())) != -1 {
                            Functions::give(player, ItemId::COINS.id(), 40);
                        }
                    } else if reply2 == 1 {
                        Functions::npcsay(player, n, &arr!([s("Done")])).await;
                        if player.get_carried_items().remove(&Item::new(ItemId::SILK.id())) != -1 {
                            Functions::give(player, ItemId::COINS.id(), 50);
                        }
                    }
                } else if menu == 2 {
                    Functions::npcsay(player, n, &arr!([s("You'll never get that much for it"), s("I'll be generous and give you 50 for it")])).await;
                    let reply: i32 = Functions::multi_4(player, n, false, &arr!([s("Ok I guess 50 will do"), s("I'll give it to you for 60"), s("No that is not enough")])).await;
                    if reply == 0 {
                        Functions::say_3(player, n, &arr!([s("Ok I guess 50 will do")])).await;
                        if player.get_carried_items().remove(&Item::new(ItemId::SILK.id())) != -1 {
                            Functions::give(player, ItemId::COINS.id(), 50);
                        }
                    } else if reply == 1 {
                        Functions::say_3(player, n, &arr!([s("I'll give it you for 60")])).await;
                        Functions::npcsay(player, n, &arr!([s("You drive a hard bargain"), s("but I guess that will have to do")])).await;
                        if player.get_carried_items().remove(&Item::new(ItemId::SILK.id())) != -1 {
                            Functions::give(player, ItemId::COINS.id(), 60);
                        }
                    } else if reply == 2 {
                        Functions::say_3(player, n, &arr!([s("No that is not enough")])).await;
                    }
                } else if menu == 3 {
                    Functions::npcsay(player, n, &arr!([s("Don't be ridiculous that is far to much"), s("You insult me with that price")])).await;
                }
            } else {
                Functions::npcsay(player, n, &arr!([s("I buy silk"), s("If you get any silk to sell bring it here")])).await;
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::SILK_MERCHANT.id();
    }
}
