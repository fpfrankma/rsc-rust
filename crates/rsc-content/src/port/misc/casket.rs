// Translated from com.openrsc.server.plugins.authentic.misc.Casket by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Casket(CasketFields): Obj, "com.openrsc.server.plugins.authentic.misc.Casket" [OpInvTrigger] {
    }
    methods {
        OP_INV_TRIGGER_BLOCK_OP_INV: fn(&Obj, &Player, Option<i32>, &Item, &Str) -> bool = |this, player, inv_index, item, command| Casket::of(this).block_op_inv(player, inv_index, item, command);
        OP_INV_TRIGGER_ON_OP_INV: for<'b> fn(&'b Obj, &'b Player, Option<i32>, &'b Item, &'b Str) -> Later<'b, ()> = |this, player, inv_index, item, command| Casket::of(this).on_op_inv(player, inv_index, item, command);
    }
}

impl Casket {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_op_inv(&self, player: &Player, inv_index: Option<i32>, item: &Item, command: &Str) -> bool {
        return item.get_catalog_id() == ItemId::CASKET.id();
    }
    pub fn on_op_inv<'a>(&'a self, player: &'a Player, inv_index: Option<i32>, item: &'a Item, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if item.get_catalog_id() == ItemId::CASKET.id() {
                let random_chance_open: i32 = DataConversions::random(0, 1081);
                Functions::mes(&arr!([s("you open the casket")]));
                Functions::delay_1(2).await;
                if player.get_carried_items().remove(&Item::new(ItemId::CASKET.id())) == -1 {
                    return;
                }
                player.player_server_message(MessageType::QUEST, &s("you find some treasure inside!"));
                if random_chance_open <= 585 {
                    let random_chance_coin: i32 = DataConversions::random(0, 6);
                    if random_chance_coin == 0 {
                        Functions::give(player, ItemId::COINS.id(), 10);
                    } else if random_chance_coin == 1 {
                        Functions::give(player, ItemId::COINS.id(), 20);
                    } else if random_chance_coin == 2 {
                        Functions::give(player, ItemId::COINS.id(), 40);
                    } else if random_chance_coin == 3 {
                        Functions::give(player, ItemId::COINS.id(), 80);
                    } else if random_chance_coin == 4 {
                        Functions::give(player, ItemId::COINS.id(), 160);
                    } else if random_chance_coin == 5 {
                        Functions::give(player, ItemId::COINS.id(), 320);
                    } else {
                        Functions::give(player, ItemId::COINS.id(), 640);
                    }
                } else if random_chance_open <= 859 {
                    Functions::give(player, ItemId::UNCUT_SAPPHIRE.id(), 1);
                } else if random_chance_open <= 990 {
                    Functions::give(player, ItemId::UNCUT_EMERALD.id(), 1);
                } else if random_chance_open <= 1047 {
                    Functions::give(player, ItemId::UNCUT_RUBY.id(), 1);
                } else if random_chance_open <= 1064 {
                    Functions::give(player, ItemId::UNCUT_DIAMOND.id(), 1);
                } else {
                    let random_chance_key: i32 = DataConversions::random(0, 1);
                    if random_chance_key == 0 {
                        Functions::give(player, ItemId::TOOTH_KEY_HALF.id(), 1);
                    } else {
                        Functions::give(player, ItemId::LOOP_KEY_HALF.id(), 1);
                    }
                }
            }
        })
    }
}
