// Translated from com.openrsc.server.plugins.authentic.npcs.portsarim.WormBrain by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub WormBrain(WormBrainFields): Obj, "com.openrsc.server.plugins.authentic.npcs.portsarim.WormBrain" [OpBoundTrigger] {
    }
    methods {
        OP_BOUND_TRIGGER_BLOCK_OP_BOUND: fn(&Obj, &Player, &GameObject, Option<i32>) -> bool = |this, player, obj, click| WormBrain::of(this).block_op_bound(player, obj, click);
        OP_BOUND_TRIGGER_ON_OP_BOUND: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, Option<i32>) -> Later<'b, ()> = |this, player, obj, click| WormBrain::of(this).on_op_bound(player, obj, click);
    }
}

impl WormBrain {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_op_bound(&self, player: &Player, obj: &GameObject, click: Option<i32>) -> bool {
        return false;
    }
    pub fn on_op_bound<'a>(&'a self, player: &'a Player, obj: &'a GameObject, click: Option<i32>) -> Later<'a, ()> {
        Box::pin(async move {
        })
    }
    pub fn default_conversation<'a>(&'a self, player: &'a Player, npc: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, npc, &arr!([s("Me not sure. Me pick some stuff up and take it away")])).await;
            Functions::say_3(player, npc, &arr!([s("Well, did the stuff belong to you?")])).await;
            Functions::npcsay(player, npc, &arr!([s("Umm...no")])).await;
            Functions::say_3(player, npc, &arr!([s("Well, that would be why then")])).await;
            Functions::npcsay(player, npc, &arr!([s("Oh, right")])).await;
        })
    }
    pub fn dragon_slayer_conversation<'a>(&'a self, player: &'a Player, npc: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, npc, &arr!([s("So? Why should I be giving it to you? What you do for Wormbrain?")])).await;
            let option: i32 = Functions::multi_3(player, npc, &arr!([s("I'm not going to do anything for you. Forget it"), s("I'll let you live. I could just kill you"), s("I suppose I could pay you for the map piece ..."), s("Where did you get the map piece from?")])).await;
            if option == 0 {
                Functions::npcsay(player, npc, &arr!([s("Be dat way then")])).await;
            } else if option == 1 {
                Functions::npcsay(player, npc, &arr!([s("Ha! Me in here and you out dere. You not get map piece")])).await;
            } else if option == 2 {
                Functions::say_3(player, npc, &arr!([s("Say, 500 coins?")])).await;
                Functions::npcsay(player, npc, &arr!([s("Me not stooped, it worth at least 10,000 coins!")])).await;
                self.dragon_slayer_payment_option(player, npc).await;
            } else if option == 3 {
                Functions::npcsay(player, npc, &arr!([s("We rob house of stupid wizard. She very old, not put up much fight at all. Hahaha!")])).await;
                Functions::say_3(player, npc, &arr!([s("Uh ... Hahaha")])).await;
                Functions::npcsay(player, npc, &arr!([s("Her house full of pictures of a city on island and old pictures of people"), s("Me not recognise island"), s("Me find map piece"), s("Me not know what it is, but it in locked box so me figure it important"), s("But, by the time me get box open, other goblins gone"), s("Then me not run fast enough and guards catch me"), s("But now you want map piece so must be special! What do for me to get it?")])).await;
            }
        })
    }
    pub fn dragon_slayer_payment_option<'a>(&'a self, player: &'a Player, npc: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            let option: i32 = Functions::multi_3(player, npc, &arr!([s("You must be joking! Forget it"), s("Aright then, 10,000 it is")])).await;
            if option == 0 {
                Functions::npcsay(player, npc, &arr!([s("Fine, you not get map piece")])).await;
            } else if option == 1 {
                if Functions::ifheld_3(player, ItemId::COINS.id(), 10000) {
                    if player.get_carried_items().remove(&Item::new_int_int(ItemId::COINS.id(), 10000)) == -1 {
                        return;
                    }
                    player.message(&s("You buy the map piece from Wormbrain"));
                    Functions::npcsay(player, npc, &arr!([s("Fank you very much! Now me can bribe da guards, hehehe")])).await;
                    Functions::give(player, ItemId::MAP_PIECE_1.id(), 1);
                } else {
                    Functions::say_3(player, npc, &arr!([s("Oops, I don't have enough on me")])).await;
                    Functions::npcsay(player, npc, &arr!([s("Comes back when you has enough")])).await;
                }
            }
        })
    }
}
