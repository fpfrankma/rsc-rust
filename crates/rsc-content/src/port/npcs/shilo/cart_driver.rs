// Translated from com.openrsc.server.plugins.authentic.npcs.shilo.CartDriver by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub CartDriver(CartDriverFields): Obj, "com.openrsc.server.plugins.authentic.npcs.shilo.CartDriver" [TalkNpcTrigger, OpLocTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| CartDriver::of(this).block_talk_npc(player, n);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| CartDriver::of(this).on_talk_npc(player, n);
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| CartDriver::of(this).block_op_loc(player, obj, command);
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, command| CartDriver::of(this).on_op_loc(player, obj, command);
    }
}

impl CartDriver {
    pub const TRAVEL_CART_SHILO: i32 = 768;
    pub const TRAVEL_CART_BRIMHAVEN: i32 = 769;
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::CART_DRIVER_SHILO.id() || n.get_id() == NpcId::CART_DRIVER_BRIMHAVEN.id();
    }
    pub fn cart_ride_shilo<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, n, &arr!([s("I am offering a cart ride to Brimhaven if you're interested!"), s("It will cost 500 Gold")])).await;
            let menu: i32 = Functions::multi_4(player, n, false, &arr!([s("Yes, that sounds great!"), s("No thanks.")])).await;
            if menu == 0 {
                Functions::say_3(player, n, &arr!([s("Yes please, I'd like to go to Brimhaven!")])).await;
                if Functions::ifheld_3(player, ItemId::COINS.id(), 500) {
                    Functions::npcsay(player, n, &arr!([s("Great!"), s("Just hop into the cart then and we'll go!")])).await;
                    player.get_carried_items().remove(&Item::new_int_int(ItemId::COINS.id(), 500));
                    Functions::mes(&arr!([s("You Hop into the cart and the driver urges the horses on.")]));
                    Functions::delay_1(2).await;
                    player.teleport(468, 662);
                    Functions::mes(&arr!([s("You take a taxing journey through the jungle to Brimhaven.")]));
                    Functions::delay_1(2).await;
                    Functions::mes(&arr!([s("You feel fatigued from the journey, but at least")]));
                    Functions::delay_1(2).await;
                    Functions::mes(&arr!([s("you didn't have to walk all that distance.")]));
                    Functions::delay_1(2).await;
                } else {
                    Functions::npcsay(player, n, &arr!([s("Sorry, but it looks as if you don't have enough money."), s("Come back and see me when you have enough for the ride.")])).await;
                }
            } else if menu == 1 {
                Functions::say_3(player, n, &arr!([s("No thanks.")])).await;
                Functions::npcsay(player, n, &arr!([s("Ok Bwana, let me know if you change your mind.")])).await;
            }
        })
    }
    pub fn cart_ride_brimhaven<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if player.get_quest_stage(ServerConstantsQuests::SHILO_VILLAGE) == -1 {
                Functions::npcsay(player, n, &arr!([s("I am offering a cart ride to Shilo Village if you're interested!"), s("It will cost 500 Gold")])).await;
                let menu: i32 = Functions::multi_4(player, n, false, &arr!([s("Yes, that sounds great!"), s("No thanks.")])).await;
                if menu == 0 {
                    Functions::say_3(player, n, &arr!([s("Yes please, I'd like to go to Shilo Village!")])).await;
                    if Functions::ifheld_3(player, ItemId::COINS.id(), 500) {
                        Functions::npcsay(player, n, &arr!([s("Great!"), s("Just hop into the cart then and we'll go!")])).await;
                        player.get_carried_items().remove(&Item::new_int_int(ItemId::COINS.id(), 500));
                        Functions::mes(&arr!([s("You Hop into the cart and the driver urges the horses on.")]));
                        Functions::delay_1(2).await;
                        player.teleport(417, 855);
                        Functions::mes(&arr!([s("You take a taxing journey through the jungle to Shilo Village.")]));
                        Functions::delay_1(2).await;
                        Functions::mes(&arr!([s("You feel fatigued from the journey, but at least")]));
                        Functions::delay_1(2).await;
                        Functions::mes(&arr!([s("you didn't have to walk all that distance.")]));
                        Functions::delay_1(2).await;
                    } else {
                        Functions::npcsay(player, n, &arr!([s("Sorry, but it looks as if you don't have enough money."), s("Come back and see me when you have enough for the ride.")])).await;
                    }
                } else if menu == 1 {
                    Functions::say_3(player, n, &arr!([s("No thanks.")])).await;
                    Functions::npcsay(player, n, &arr!([s("Ok Bwana, let me know if you change your mind.")])).await;
                }
            } else {
                Functions::npcsay(player, n, &arr!([s("We used to run cart trips down to Shilo Village in south Karamja"), s("Since the troubles we had"), s("we've had to stop them though"), s("too many people got killed")])).await;
            }
        })
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::CART_DRIVER_SHILO.id() {
                Functions::say_3(player, n, &arr!([s("Hello!")])).await;
                Functions::npcsay(player, n, &arr!([s("Hello Bwana!")])).await;
                self.cart_ride_shilo(player, n).await;
            } else if n.get_id() == NpcId::CART_DRIVER_BRIMHAVEN.id() {
                Functions::say_3(player, n, &arr!([s("Hello!")])).await;
                Functions::npcsay(player, n, &arr!([s("Hello Bwana!")])).await;
                self.cart_ride_brimhaven(player, n).await;
            }
        })
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        return obj.get_id() == CartDriver::TRAVEL_CART_SHILO || obj.get_id() == CartDriver::TRAVEL_CART_BRIMHAVEN;
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == CartDriver::TRAVEL_CART_SHILO {
                if command.equals_ignore_case(&s("Board")) {
                    player.message(&s("This looks like a sturdy travelling cart."));
                    let driver: Npc = Functions::ifnearvisnpc(player, NpcId::CART_DRIVER_SHILO.id(), 10);
                    if !driver.is_null() {
                        driver.teleport(player.get_x(), player.get_y());
                        Functions::delay().await;
                        Functions::npc_walk_from_player(player, &driver);
                        player.message(&s("A nearby man walks over to you."));
                        self.cart_ride_shilo(player, &driver).await;
                    } else {
                        player.message(&s("The cart driver is currently busy."));
                    }
                } else if command.equals_ignore_case(&s("Look")) {
                    player.message(&s("A sturdy travelling cart built for long trips through jungle areas."));
                }
            } else if obj.get_id() == CartDriver::TRAVEL_CART_BRIMHAVEN {
                if command.equals_ignore_case(&s("Board")) {
                    player.message(&s("This looks like a sturdy travelling cart."));
                    let driver: Npc = Functions::ifnearvisnpc(player, NpcId::CART_DRIVER_BRIMHAVEN.id(), 10);
                    if !driver.is_null() {
                        driver.teleport(player.get_x(), player.get_y());
                        Functions::delay().await;
                        Functions::npc_walk_from_player(player, &driver);
                        player.message(&s("A nearby man walks over to you."));
                        self.cart_ride_brimhaven(player, &driver).await;
                    } else {
                        player.message(&s("The cart driver is currently busy."));
                    }
                } else if command.equals_ignore_case(&s("Look")) {
                    player.message(&s("A sturdy travelling cart built for long trips through jungle areas."));
                }
            }
        })
    }
}
