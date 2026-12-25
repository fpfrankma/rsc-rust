// Translated from com.openrsc.server.plugins.authentic.npcs.alkharid.SilkTrader by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub SilkTrader(SilkTraderFields): Obj, "com.openrsc.server.plugins.authentic.npcs.alkharid.SilkTrader" [TalkNpcTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| SilkTrader::of(this).block_talk_npc(player, n);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| SilkTrader::of(this).on_talk_npc(player, n);
    }
}

impl SilkTrader {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::SILK_TRADER.id();
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            let mut options: Array<Str> = null();
            Functions::npcsay(player, n, &arr!([s("Do you want to buy any fine silks?")])).await;
            if player.get_quest_stage(ServerConstantsQuests::FAMILY_CREST) <= 2 || player.get_quest_stage(ServerConstantsQuests::FAMILY_CREST) >= 5 {
                options = arr!([s("How much are they?"), s("No. Silk doesn't suit me")]);
            } else {
                options = arr!([s("How much are they?"), s("No. Silk doesn't suit me"), s("I'm in search of a man named adam fitzharmon")]);
            }
            let option1: i32 = Functions::multi_3(player, n, &options).await;
            if option1 == 0 {
                Functions::npcsay(player, n, &arr!([s("3 Coins")])).await;
                let mut can_haggle: bool = true;
                let silk_options: List<Str> = List::<Str>::new();
                silk_options.add(&s("No. That's too much for me"));
                silk_options.add(&s("OK, that sounds good"));
                let final_silk_options: Array<Str> = Array::<Str>::new(silk_options.size());
                let option2: i32 = Functions::multi_4(player, n, false, &silk_options.to_array_in(&final_silk_options)).await;
                if option2 == 0 {
                    Functions::say_3(player, n, &arr!([s("No. That's too much for me")])).await;
                    if !can_haggle {
                        Functions::npcsay(player, n, &arr!([s("That's as low as I go"), s("I'm not selling it for any less"), s("You'll probably go and sell it in Varrock for a profit anyway")])).await;
                    } else {
                        Functions::npcsay(player, n, &arr!([s("Two coins and that's as low as I'll go"), s("I'm not selling it for any less"), s("You'll probably go and sell it in Varrock for a profit anyway")])).await;
                        let option3: i32 = Functions::multi_3(player, n, &arr!([s("Two coins sounds good"), s("No, really. I don't want it")])).await;
                        if option3 == 0 {
                            player.message(&s("You buy some silk for 2 coins"));
                            if player.get_carried_items().remove(&Item::new_int_int(ItemId::COINS.id(), 2)) > -1 {
                                Functions::give(player, ItemId::SILK.id(), 1);
                            } else {
                                Functions::say_3(player, n, &arr!([s("Oh dear. I don't have enough money")])).await;
                            }
                        } else if option3 == 1 {
                            Functions::npcsay(player, n, &arr!([s("OK, but that's the best price you're going to get")])).await;
                        }
                    }
                } else if option2 == 1 {
                    Functions::say_3(player, n, &arr!([s("Ok, that sounds good")])).await;
                    if player.get_carried_items().remove(&Item::new_int_int(ItemId::COINS.id(), 3)) > -1 {
                        Functions::give(player, ItemId::SILK.id(), 1);
                        player.message(&s("You buy some silk for 3 coins"));
                    } else {
                        Functions::say_3(player, n, &arr!([s("Oh dear. I don't have enough money")])).await;
                    }
                }
            } else if option1 == 2 {
                Functions::npcsay(player, n, &arr!([s("I haven't seen him"), s("I'm sure if he's been to Al Kharid recently"), s("Someone around here will have seen him though")])).await;
            }
        })
    }
}
