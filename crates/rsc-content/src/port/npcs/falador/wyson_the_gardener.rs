// Translated from com.openrsc.server.plugins.authentic.npcs.falador.WysonTheGardener by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub WysonTheGardener(WysonTheGardenerFields): Obj, "com.openrsc.server.plugins.authentic.npcs.falador.WysonTheGardener" [TalkNpcTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| WysonTheGardener::of(this).block_talk_npc(player, n);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| WysonTheGardener::of(this).on_talk_npc(player, n);
    }
}

impl WysonTheGardener {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::WYSON_THE_GARDENER.id();
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            let mut option: i32 = 0;
            let mut op: i32 = 0;
            if player.get_quest_stage(ServerConstantsQuests::GOBLIN_DIPLOMACY) == -1 {
                Functions::npcsay(player, n, &arr!([s("Hey i have heard you are looking for woad leaves")])).await;
                op = Functions::multi_3(player, n, &arr!([s("Well yes I am. Can you get some?"), s("Who told you that?")])).await;
                if op == 1 {
                    Functions::npcsay(player, n, &arr!([s("I can't remember now. Someone who visits this park"), s("I happen to have some woad leaves lying around"), s("Would you like to buy some?")])).await;
                    let op2: i32 = Functions::multi_3(player, n, &arr!([s("Oh yes please"), s("No thanks not right now")])).await;
                    if op2 == 1 {
                        return;
                    }
                }
            } else {
                Functions::npcsay(player, n, &arr!([s("I am the gardener round here"), s("Do you have any gardening that needs doing?")])).await;
                option = Functions::multi_3(player, n, &arr!([s("I'm looking for woad leaves"), s("Not right now thanks")])).await;
            }
            if option == 0 {
                if player.get_quest_stage(ServerConstantsQuests::GOBLIN_DIPLOMACY) == -1 && op == 0 {
                    Functions::npcsay(player, n, &arr!([s("Yes I have some somewhere")])).await;
                    Functions::say_3(player, n, &arr!([s("Can I buy one please?")])).await;
                    Functions::say_3(player, n, &arr!([s("Can I buy one please?")])).await;
                } else if player.get_quest_stage(ServerConstantsQuests::GOBLIN_DIPLOMACY) > 0 {
                    Functions::npcsay(player, n, &arr!([s("Well luckily for you I may have some around here somewhere")])).await;
                    Functions::say_3(player, n, &arr!([s("Can I buy one please?")])).await;
                }
                Functions::npcsay(player, n, &arr!([s("How much are you willing to pay?")])).await;
                let sub_option: i32 = Functions::multi_3(player, n, &arr!([s("How about 5 coins?"), s("How about 10 coins?"), s("How about 15 coins?"), s("How about 20 coins?")])).await;
                if sub_option == 0 {
                    Functions::npcsay(player, n, &arr!([s("No No thats far too little. Woad leaves are hard to get you know"), s("I used to have plenty but someone kept stealing them off me")])).await;
                } else if sub_option == 1 {
                    Functions::npcsay(player, n, &arr!([s("No No thats far to little. Woad leaves are hard to get you know"), s("I used to have plenty but someone kept stealing them off me")])).await;
                } else if sub_option == 2 {
                    Functions::npcsay(player, n, &arr!([s("Mmmm Ok that sounds fair.")])).await;
                    if player.get_carried_items().remove(&Item::new_int_int(ItemId::COINS.id(), 15)) != -1 {
                        Functions::give(player, ItemId::WOAD_LEAF.id(), 1);
                        player.message(&s("You give wyson 15 coins"));
                        player.message(&s("Wyson the gardener gives you some woad leaves"));
                    } else {
                        Functions::say_3(player, n, &arr!([s("I dont have enough coins to buy the leaves. I'll come back later")])).await;
                    }
                } else if sub_option == 3 {
                    Functions::npcsay(player, n, &arr!([s("Ok that's more than fair.")])).await;
                    if player.get_carried_items().remove(&Item::new_int_int(ItemId::COINS.id(), 20)) != -1 {
                        player.message(&s("You give wyson 20 coins"));
                        player.message(&s("Wyson the gardener gives you some woad leaves"));
                        Functions::give(player, ItemId::WOAD_LEAF.id(), 2);
                        Functions::npcsay(player, n, &arr!([s("Here have some more you're a generous person")])).await;
                        player.message(&s("Wyson the gardener gives you some more leaves"));
                    } else {
                        Functions::say_3(player, n, &arr!([s("I dont have enough coins to buy the leaves. I'll come back later")])).await;
                    }
                }
            }
        })
    }
}
