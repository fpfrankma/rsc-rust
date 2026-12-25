// Translated from com.openrsc.server.plugins.authentic.minigames.gnomerestaurant.GnomeRestaurant by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub GnomeRestaurant(GnomeRestaurantFields): Obj, "com.openrsc.server.plugins.authentic.minigames.gnomerestaurant.GnomeRestaurant" [MiniGameInterface, TalkNpcTrigger, OpInvTrigger, DropObjTrigger] {
    }
    methods {
        MINI_GAME_INTERFACE_GET_MINI_GAME_ID: fn(&Obj) -> i32 = |this| GnomeRestaurant::of(this).get_mini_game_id();
        MINI_GAME_INTERFACE_GET_MINI_GAME_NAME: fn(&Obj) -> Str = |this| GnomeRestaurant::of(this).get_mini_game_name();
        MINI_GAME_INTERFACE_IS_MEMBERS: fn(&Obj) -> bool = |this| GnomeRestaurant::of(this).is_members();
        MINI_GAME_INTERFACE_HANDLE_REWARD: fn(&Obj, &Player) = |this, player| GnomeRestaurant::of(this).handle_reward(player);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| GnomeRestaurant::of(this).block_talk_npc(player, n);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, npc| GnomeRestaurant::of(this).on_talk_npc(player, npc);
        OP_INV_TRIGGER_BLOCK_OP_INV: fn(&Obj, &Player, Option<i32>, &Item, &Str) -> bool = |this, player, inv_index, item, command| GnomeRestaurant::of(this).block_op_inv(player, inv_index, item, command);
        OP_INV_TRIGGER_ON_OP_INV: for<'b> fn(&'b Obj, &'b Player, Option<i32>, &'b Item, &'b Str) -> Later<'b, ()> = |this, player, inv_index, item, command| GnomeRestaurant::of(this).on_op_inv(player, inv_index, item, command);
        DROP_OBJ_TRIGGER_ON_DROP_OBJ: for<'b> fn(&'b Obj, &'b Player, Option<i32>, &'b Item, Option<bool>) -> Later<'b, ()> = |this, player, inv_index, item, from_inventory| GnomeRestaurant::of(this).on_drop_obj(player, inv_index, item, from_inventory);
        DROP_OBJ_TRIGGER_BLOCK_DROP_OBJ: fn(&Obj, &Player, Option<i32>, &Item, Option<bool>) -> bool = |this, player, inv_index, item, from_inventory| GnomeRestaurant::of(this).block_drop_obj(player, inv_index, item, from_inventory);
    }
}

impl GnomeRestaurant {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn get_mini_game_id(&self) -> i32 {
        return Minigames::GNOME_RESTAURANT;
    }
    pub fn get_mini_game_name(&self) -> Str {
        return s("Gnome Restaurant (members)");
    }
    pub fn is_members(&self) -> bool {
        return true;
    }
    pub fn handle_reward(&self, player: &Player) {
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::ALUFT_GIANNE.id();
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, npc: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if npc.get_id() == NpcId::ALUFT_GIANNE.id() {
                if !player.get_cache().has_key(&s("gnome_cooking")) {
                    self.start_gnome_restaurant(player, npc).await;
                } else {
                    let stage: i32 = player.get_cache().get_int(&s("gnome_cooking"));
                    match stage {
                        1 => {
                            self.assign_cheese_tomato_batta(player, npc).await;
                        }
                        2 => {
                            Functions::say_3(player, npc, &arr!([s("Hi mr gianne")])).await;
                            Functions::npcsay(player, npc, &arr!([s("call me aluft")])).await;
                            Functions::say_3(player, npc, &arr!([s("ok")])).await;
                            Functions::npcsay(player, npc, &arr!([s("so how did you get on?")])).await;
                            if player.get_carried_items().has_catalog_id_2(ItemId::CHEESE_AND_TOMATO_BATTA.id(), &Optional::of(&Some(false))) {
                                self.assign_chocolate_bomb(player, npc).await;
                            } else {
                                Functions::say_3(player, npc, &arr!([s("erm.. not quite done yet")])).await;
                                Functions::npcsay(player, npc, &arr!([s("ok, let me know when you are"), s("i need one cheese and tomato batta")])).await;
                            }
                        }
                        3 => {
                            Functions::say_3(player, npc, &arr!([s("hi aluft")])).await;
                            Functions::npcsay(player, npc, &arr!([s("hello there, how did you get on")])).await;
                            if player.get_carried_items().has_catalog_id_2(ItemId::CHOCOLATE_BOMB.id(), &Optional::of(&Some(false))) {
                                self.assign_toad_batta(player, npc).await;
                            } else {
                                Functions::say_3(player, npc, &arr!([s("i haven't made it yet")])).await;
                                Functions::npcsay(player, npc, &arr!([s("just follow the instructions carefully"), s("i need one choc bomb")])).await;
                            }
                        }
                        4 => {
                            Functions::say_3(player, npc, &arr!([s("hi mr gianne")])).await;
                            Functions::npcsay(player, npc, &arr!([s("aluft")])).await;
                            Functions::say_3(player, npc, &arr!([s("sorry, aluft")])).await;
                            Functions::npcsay(player, npc, &arr!([s("so where's my toad batta?")])).await;
                            if player.get_carried_items().has_catalog_id_2(ItemId::TOAD_BATTA.id(), &Optional::of(&Some(false))) {
                                self.assign_worm_hole(player, npc).await;
                            } else {
                                Functions::say_3(player, npc, &arr!([s("i'm not done yet")])).await;
                                Functions::npcsay(player, npc, &arr!([s("ok, quick as you can though")])).await;
                                Functions::say_3(player, npc, &arr!([s("no problem")])).await;
                            }
                        }
                        5 => {
                            Functions::say_3(player, npc, &arr!([s("hello again aluft")])).await;
                            Functions::npcsay(player, npc, &arr!([s("hello traveller, how did you do?")])).await;
                            if player.get_carried_items().has_catalog_id_2(ItemId::WORM_HOLE.id(), &Optional::of(&Some(false))) {
                                self.assign_toad_crunchies(player, npc).await;
                            } else {
                                Functions::say_3(player, npc, &arr!([s("i'm not done yet")])).await;
                                Functions::npcsay(player, npc, &arr!([s("ok, quick as you can though"), s("i need one worm hole")])).await;
                                Functions::say_3(player, npc, &arr!([s("no problem")])).await;
                            }
                        }
                        6 => {
                            Functions::say_3(player, npc, &arr!([s("hi aluft\"")])).await;
                            Functions::npcsay(player, npc, &arr!([s("hello, how are you getting on?")])).await;
                            if player.get_carried_items().has_catalog_id_2(ItemId::TOAD_CRUNCHIES.id(), &Optional::of(&Some(false))) {
                                self.complete_gnome_restaurant(player, npc).await;
                            } else {
                                Functions::say_3(player, npc, &arr!([s("no luck so for")])).await;
                                Functions::npcsay(player, npc, &arr!([s("ok then but don't take too long"), s("i need one toad crunchie")])).await;
                            }
                        }
                        7 => {
                            if player.get_cache().has_key(&s("gnome_restaurant_job")) {
                                Functions::say_3(player, npc, &arr!([s("hi aluft")])).await;
                                self.my_current_job(player, npc).await;
                            } else {
                                Functions::say_3(player, npc, &arr!([s("hello again aluft")])).await;
                                Functions::npcsay(player, npc, &arr!([s("well hello there traveller"), s("have you come to help me out?")])).await;
                                let menu: i32 = Functions::multi_3(player, npc, &arr!([s("sorry aluft, i'm too busy"), s("i would be glad to help")])).await;
                                if menu == 0 {
                                    Functions::npcsay(player, npc, &arr!([s("no worries, let me know when you're free")])).await;
                                } else if menu == 1 {
                                    Functions::npcsay(player, npc, &arr!([s("good stuff")])).await;
                                    self.randomize_job(player, npc).await;
                                }
                            }
                        }
                        _ => {}
                    }
                }
            }
        })
    }
    pub fn randomize_job<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            let randomize: i32 = DataConversions::random(0, 8);
            if randomize == 0 {
                Functions::npcsay(player, n, &arr!([s("can you make me a two worm batta's, one toad batta..."), s("...and one veg batta please")])).await;
                Functions::say_3(player, n, &arr!([s("ok then")])).await;
            } else if randomize == 1 {
                Functions::npcsay(player, n, &arr!([s("ok, i need a choc bomb, two choc crunchies and two toad crunchies")])).await;
                Functions::say_3(player, n, &arr!([s("no problem")])).await;
            } else if randomize == 2 {
                Functions::npcsay(player, n, &arr!([s("i need two portions of choc crunchies please")])).await;
                Functions::say_3(player, n, &arr!([s("no problem")])).await;
            } else if randomize == 3 {
                Functions::npcsay(player, n, &arr!([s("i just need one choc bomb and two choc crunchies please")])).await;
                Functions::say_3(player, n, &arr!([s("no problem")])).await;
            } else if randomize == 4 {
                Functions::npcsay(player, n, &arr!([s("excellent, i need two veg batta's and one worm hole")])).await;
                Functions::say_3(player, n, &arr!([s("no problem")])).await;
            } else if randomize == 5 {
                Functions::npcsay(player, n, &arr!([s("can you make me a one veg ball, one twisted toads legs..."), s("...and one worm hole please")])).await;
                Functions::say_3(player, n, &arr!([s("ok then")])).await;
            } else if randomize == 6 {
                Functions::npcsay(player, n, &arr!([s("i need one cheese and tomato batta,one veg ball..."), s("...and two portions of worm crunchies please")])).await;
                Functions::say_3(player, n, &arr!([s("ok, i'll do my best")])).await;
            } else if randomize == 7 {
                Functions::npcsay(player, n, &arr!([s("can you make a two spice crunchies, one fruit batta..."), s("...a choc bomb and a veg ball please chef")])).await;
                Functions::say_3(player, n, &arr!([s("i'll try")])).await;
            } else if randomize == 8 {
                Functions::npcsay(player, n, &arr!([s("i just need one tangled toads legs and two worm crunchies please")])).await;
                Functions::say_3(player, n, &arr!([s("ok, i'll do my best")])).await;
            }
            if !player.get_cache().has_key(&s("gnome_restaurant_job")) {
                player.get_cache().set(&s("gnome_restaurant_job"), randomize);
            }
        })
    }
    pub fn my_current_job<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            let job: i32 = player.get_cache().get_int(&s("gnome_restaurant_job"));
            if job == 0 {
                Functions::npcsay(player, n, &arr!([s("hello again, are the dishes ready?")])).await;
                if Functions::ifheld_3(player, ItemId::WORM_BATTA.id(), 2) && player.get_carried_items().has_catalog_id_2(ItemId::VEG_BATTA.id(), &Optional::of(&Some(false))) && player.get_carried_items().has_catalog_id_2(ItemId::TOAD_BATTA.id(), &Optional::of(&Some(false))) {
                    Functions::say_3(player, n, &arr!([s("all done, here you go")])).await;
                    Functions::mes(&arr!([s("you give aluft two worm batta's a veg batta and a toad batta")]));
                    Functions::delay_1(3).await;
                    player.inc_exp(Skill::COOKING().get().id().unwrap(), 425, true);
                    for i in 0..2 {
                        player.get_carried_items().remove(&Item::new(ItemId::WORM_BATTA.id()));
                    }
                    player.get_carried_items().remove(&Item::new(ItemId::VEG_BATTA.id()));
                    player.get_carried_items().remove(&Item::new(ItemId::TOAD_BATTA.id()));
                    Functions::npcsay(player, n, &arr!([s("they look great, well done"), s("here's your share of the profit")])).await;
                    player.message(&s("mr gianne gives you 45 gold coins"));
                    Functions::give(player, ItemId::COINS.id(), 45);
                } else {
                    Functions::say_3(player, n, &arr!([s("i'm not done yet")])).await;
                    Functions::npcsay(player, n, &arr!([s("i need  two worm batta's, one toad batta"), s("...and one veg batta please"), s("be as quick as you can")])).await;
                    return;
                }
            } else if job == 1 {
                Functions::npcsay(player, n, &arr!([s("hello again, are the dishes ready?")])).await;
                if player.get_carried_items().has_catalog_id_2(ItemId::CHOCOLATE_BOMB.id(), &Optional::of(&Some(false))) && Functions::ifheld_3(player, ItemId::CHOC_CRUNCHIES.id(), 2) && Functions::ifheld_3(player, ItemId::TOAD_CRUNCHIES.id(), 2) {
                    Functions::say_3(player, n, &arr!([s("here you go aluft")])).await;
                    Functions::mes(&arr!([s("you give aluft choc bomb, two choc crunchies and two toad crunchies")]));
                    Functions::delay_1(3).await;
                    player.get_carried_items().remove(&Item::new(ItemId::CHOCOLATE_BOMB.id()));
                    for i in 0..2 {
                        player.get_carried_items().remove(&Item::new(ItemId::CHOC_CRUNCHIES.id()));
                    }
                    for i in 0..2 {
                        player.get_carried_items().remove(&Item::new(ItemId::TOAD_CRUNCHIES.id()));
                    }
                    player.inc_exp(Skill::COOKING().get().id().unwrap(), 675, true);
                    Functions::npcsay(player, n, &arr!([s("they look great, well done"), s("here's your share of the profit")])).await;
                    player.message(&s("mr gianne gives you 75 gold coins"));
                    Functions::give(player, ItemId::COINS.id(), 75);
                } else {
                    Functions::say_3(player, n, &arr!([s("i'm not done yet")])).await;
                    Functions::npcsay(player, n, &arr!([s("ok, i need a choc bomb, two choc crunchies and two toad crunchies"), s("don't take too long"), s("it's a full house tonight")])).await;
                    return;
                }
            } else if job == 2 {
                Functions::npcsay(player, n, &arr!([s("hello again traveller how did you do?")])).await;
                if Functions::ifheld_3(player, ItemId::CHOC_CRUNCHIES.id(), 2) {
                    Functions::say_3(player, n, &arr!([s("here you go aluft")])).await;
                    Functions::mes(&arr!([s("you aluft two portions of choc crunchies")]));
                    Functions::delay_1(3).await;
                    for i in 0..2 {
                        player.get_carried_items().remove(&Item::new(ItemId::CHOC_CRUNCHIES.id()));
                    }
                    player.inc_exp(Skill::COOKING().get().id().unwrap(), 300, true);
                    Functions::npcsay(player, n, &arr!([s("they look great, well done"), s("here's your share of the profit")])).await;
                    player.message(&s("mr gianne gives you 30 gold coins"));
                    Functions::give(player, ItemId::COINS.id(), 30);
                } else {
                    Functions::say_3(player, n, &arr!([s("i'm not done yet")])).await;
                    Functions::npcsay(player, n, &arr!([s("i just need two choc crunchies"), s("should be easy")])).await;
                    return;
                }
            } else if job == 3 {
                Functions::npcsay(player, n, &arr!([s("hello again traveller how did you do?")])).await;
                if player.get_carried_items().has_catalog_id_2(ItemId::CHOCOLATE_BOMB.id(), &Optional::of(&Some(false))) && Functions::ifheld_3(player, ItemId::CHOC_CRUNCHIES.id(), 2) {
                    Functions::say_3(player, n, &arr!([s("here you go aluft")])).await;
                    Functions::mes(&arr!([s("you give aluft one choc bomb and two choc crunchies")]));
                    Functions::delay_1(3).await;
                    player.get_carried_items().remove(&Item::new(ItemId::CHOCOLATE_BOMB.id()));
                    for i in 0..2 {
                        player.get_carried_items().remove(&Item::new(ItemId::CHOC_CRUNCHIES.id()));
                    }
                    player.inc_exp(Skill::COOKING().get().id().unwrap(), 425, true);
                    Functions::npcsay(player, n, &arr!([s("they look great, well done"), s("here's your share of the profit")])).await;
                    player.message(&s("mr gianne gives you 45 gold coins"));
                    Functions::give(player, ItemId::COINS.id(), 45);
                } else {
                    Functions::say_3(player, n, &arr!([s("i'm not done yet")])).await;
                    Functions::npcsay(player, n, &arr!([s("i need one choc bomb and two choc crunchies please")])).await;
                    return;
                }
            } else if job == 4 {
                Functions::npcsay(player, n, &arr!([s("hello again traveller how did you do?")])).await;
                if Functions::ifheld_3(player, ItemId::VEG_BATTA.id(), 2) && player.get_carried_items().has_catalog_id_2(ItemId::WORM_HOLE.id(), &Optional::of(&Some(false))) {
                    Functions::say_3(player, n, &arr!([s("here you go aluft")])).await;
                    Functions::mes(&arr!([s("you give aluft two veg batta's and a worm hole")]));
                    Functions::delay_1(3).await;
                    for i in 0..2 {
                        player.get_carried_items().remove(&Item::new(ItemId::VEG_BATTA.id()));
                    }
                    player.get_carried_items().remove(&Item::new(ItemId::WORM_HOLE.id()));
                    player.inc_exp(Skill::COOKING().get().id().unwrap(), 425, true);
                    Functions::npcsay(player, n, &arr!([s("they look great, well done"), s("here's your share of the profit")])).await;
                    player.message(&s("mr gianne gives you 45 gold coins"));
                    Functions::give(player, ItemId::COINS.id(), 45);
                } else {
                    Functions::say_3(player, n, &arr!([s("i'm not done yet")])).await;
                    Functions::npcsay(player, n, &arr!([s("ok, i need two veg batta's and one worm hole"), s("ok, but try not to take too long"), s("it's a full house tonight")])).await;
                    return;
                }
            } else if job == 5 {
                Functions::npcsay(player, n, &arr!([s("hello again, are the dishes ready?")])).await;
                if player.get_carried_items().has_catalog_id_2(ItemId::VEGBALL.id(), &Optional::of(&Some(false))) && player.get_carried_items().has_catalog_id_2(ItemId::TANGLED_TOADS_LEGS.id(), &Optional::of(&Some(false))) && player.get_carried_items().has_catalog_id_2(ItemId::WORM_HOLE.id(), &Optional::of(&Some(false))) {
                    Functions::say_3(player, n, &arr!([s("all done, here you go")])).await;
                    Functions::mes(&arr!([s("you give aluft one veg ball, one twisted toads legs and one worm hole")]));
                    Functions::delay_1(3).await;
                    player.get_carried_items().remove(&Item::new(ItemId::VEGBALL.id()));
                    player.get_carried_items().remove(&Item::new(ItemId::TANGLED_TOADS_LEGS.id()));
                    player.get_carried_items().remove(&Item::new(ItemId::WORM_HOLE.id()));
                    player.inc_exp(Skill::COOKING().get().id().unwrap(), 425, true);
                    Functions::npcsay(player, n, &arr!([s("they look great, well done"), s("here's your share of the profit")])).await;
                    player.message(&s("mr gianne gives you 45 gold coins"));
                    Functions::give(player, ItemId::COINS.id(), 45);
                } else {
                    Functions::say_3(player, n, &arr!([s("i'm not done yet")])).await;
                    Functions::npcsay(player, n, &arr!([s("i need  one veg ball, one twisted toads legs..."), s("...and one worm hole please")])).await;
                    return;
                }
            } else if job == 6 {
                Functions::npcsay(player, n, &arr!([s("hello again traveller how did you do?")])).await;
                if player.get_carried_items().has_catalog_id_2(ItemId::CHEESE_AND_TOMATO_BATTA.id(), &Optional::of(&Some(false))) && player.get_carried_items().has_catalog_id_2(ItemId::VEGBALL.id(), &Optional::of(&Some(false))) && Functions::ifheld_3(player, ItemId::WORM_CRUNCHIES.id(), 2) {
                    Functions::mes(&arr!([s("you give one cheese and tomato batta,one veg ball...")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("...and two portions of worm crunchies")]));
                    Functions::delay_1(3).await;
                    player.get_carried_items().remove(&Item::new(ItemId::CHEESE_AND_TOMATO_BATTA.id()));
                    player.get_carried_items().remove(&Item::new(ItemId::VEGBALL.id()));
                    for i in 0..2 {
                        player.get_carried_items().remove(&Item::new(ItemId::WORM_CRUNCHIES.id()));
                    }
                    player.inc_exp(Skill::COOKING().get().id().unwrap(), 550, true);
                    Functions::npcsay(player, n, &arr!([s("they look great, well done"), s("here's your share of the profit")])).await;
                    player.message(&s("mr gianne gives you 60 gold coins"));
                    Functions::give(player, ItemId::COINS.id(), 60);
                } else {
                    Functions::say_3(player, n, &arr!([s("i'm not done yet")])).await;
                    Functions::npcsay(player, n, &arr!([s("i need one cheese and tomato batta,one veg ball..."), s("...and two portions of worm crunchies please")])).await;
                    return;
                }
            } else if job == 7 {
                Functions::npcsay(player, n, &arr!([s("hello again, are the dishes ready?")])).await;
                if Functions::ifheld_3(player, ItemId::SPICE_CRUNCHIES.id(), 2) && player.get_carried_items().has_catalog_id_2(ItemId::FRUIT_BATTA.id(), &Optional::of(&Some(false))) && player.get_carried_items().has_catalog_id_2(ItemId::CHOCOLATE_BOMB.id(), &Optional::of(&Some(false))) && player.get_carried_items().has_catalog_id_2(ItemId::VEGBALL.id(), &Optional::of(&Some(false))) {
                    Functions::say_3(player, n, &arr!([s("all done, here you go")])).await;
                    Functions::mes(&arr!([s("you give aluft the tangled toads legs and two worm crunchies")]));
                    Functions::delay_1(3).await;
                    for i in 0..2 {
                        player.get_carried_items().remove(&Item::new(ItemId::SPICE_CRUNCHIES.id()));
                    }
                    player.get_carried_items().remove(&Item::new(ItemId::FRUIT_BATTA.id()));
                    player.get_carried_items().remove(&Item::new(ItemId::CHOCOLATE_BOMB.id()));
                    player.get_carried_items().remove(&Item::new(ItemId::VEGBALL.id()));
                    player.inc_exp(Skill::COOKING().get().id().unwrap(), 425, true);
                    Functions::npcsay(player, n, &arr!([s("they look great, well done"), s("here's your share of the profit")])).await;
                    player.message(&s("mr gianne gives you 45 gold coins"));
                    Functions::give(player, ItemId::COINS.id(), 45);
                } else {
                    Functions::say_3(player, n, &arr!([s("i'm not done yet")])).await;
                    Functions::npcsay(player, n, &arr!([s("i need  two spice crunchies, one fruit batta..."), s("...a choc bomb and a veg ball please")])).await;
                    return;
                }
            } else if job == 8 {
                Functions::npcsay(player, n, &arr!([s("hello again, are the dishes ready?")])).await;
                if player.get_carried_items().has_catalog_id_2(ItemId::TANGLED_TOADS_LEGS.id(), &Optional::of(&Some(false))) && Functions::ifheld_3(player, ItemId::WORM_CRUNCHIES.id(), 2) {
                    Functions::say_3(player, n, &arr!([s("all done, here you go")])).await;
                    Functions::mes(&arr!([s("you give aluft one choc bomb and two choc crunchies")]));
                    Functions::delay_1(3).await;
                    player.get_carried_items().remove(&Item::new(ItemId::TANGLED_TOADS_LEGS.id()));
                    for i in 0..2 {
                        player.get_carried_items().remove(&Item::new(ItemId::WORM_CRUNCHIES.id()));
                    }
                    player.inc_exp(Skill::COOKING().get().id().unwrap(), 425, true);
                    Functions::npcsay(player, n, &arr!([s("they look great, well done"), s("here's your share of the profit")])).await;
                    player.message(&s("mr gianne gives you 45 gold coins"));
                    Functions::give(player, ItemId::COINS.id(), 45);
                } else {
                    Functions::say_3(player, n, &arr!([s("i'm not done yet")])).await;
                    Functions::npcsay(player, n, &arr!([s("i need one tangled toads legs and two worm crunchies please")])).await;
                    return;
                }
            }
            player.get_cache().remove(&s("gnome_restaurant_job"));
            if !player.get_cache().has_key(&s("gianne_jobs_completed")) {
                player.get_cache().set(&s("gianne_jobs_completed"), 1);
            } else {
                let mut completed_jobs: i32 = player.get_cache().get_int(&s("gianne_jobs_completed"));
                player.get_cache().set(&s("gianne_jobs_completed"), { completed_jobs += 1; completed_jobs });
                if completed_jobs >= 250 {
                    {
                        let carrrying_badge: bool = player.get_carried_items().has_catalog_id_2(ItemId::GIANNE_BADGE.id(), &Optional::<Option<bool>>::empty());
                        let banked_badge: bool = player.get_bank().has_item_id(ItemId::GIANNE_BADGE.id());
                        if !carrrying_badge && !banked_badge {
                            Functions::npcsay(player, n, &arr!([s("my my, what a good chef you have become"), s("i have this special badge for the services you have offered")])).await;
                            Functions::give(player, ItemId::GIANNE_BADGE.id(), 1);
                            Functions::delay().await;
                            player.message(&s("you are given a special badge"));
                        }
                    }
                    if !player.get_cache().has_key(&s("gianne_complete_feed")) {
                        player.send_mini_game_complete(self.get_mini_game_id(), &Optional::of(&s("They have completed over 250 orders!")));
                        player.get_cache().store(&s("gianne_complete_feed"), Some(true));
                    }
                }
            }
            Functions::npcsay(player, n, &arr!([s("can you stay and make another dish?")])).await;
            let menu: i32 = Functions::multi_3(player, n, &arr!([s("sorry aluft, i'm too busy"), s("i would be glad to help")])).await;
            if menu == 0 {
                Functions::npcsay(player, n, &arr!([s("no worries, let me know when you're free")])).await;
            } else if menu == 1 {
                Functions::npcsay(player, n, &arr!([s("your a life saver")])).await;
                self.randomize_job(player, n).await;
            }
        })
    }
    pub fn block_op_inv(&self, player: &Player, inv_index: Option<i32>, item: &Item, command: &Str) -> bool {
        return item.get_catalog_id() == ItemId::GIANNE_COOK_BOOK.id();
    }
    pub fn on_op_inv<'a>(&'a self, player: &'a Player, inv_index: Option<i32>, item: &'a Item, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if item.get_catalog_id() == ItemId::GIANNE_COOK_BOOK.id() {
                player.message(&s("you open aluft's cook book"));
                player.message(&s("inside are various gnome dishes"));
                let menu: i32 = Functions::multi(player, &arr!([s("gnomebattas"), s("gnomebakes"), s("gnomecrunchies")])).await;
                if menu == 0 {
                    let batta_menu: i32 = Functions::multi(player, &arr!([s("cheese and tomato batta"), s("toad batta"), s("worm batta"), s("fruit batta"), s("veg batta")])).await;
                    if batta_menu == 0 {
                        ActionSender::send_box(player, &s("@yel@Cheese and tomato batta% %Make some gnome batta dough from the Gianne dough% %Bake the gnome batta, once removed place cheese and then tomato on top% %Place batta in oven once more untill cheese has melted, remove and top with equaleaves."), true);
                    } else if batta_menu == 1 {
                        ActionSender::send_box(player, &s("@yel@Toad batta% %Make some gnome batta dough from the Gianne dough% %Bake the gnome batta, mix some equa leaves with your toad's legs and then add some gnomespice% %Place the seasoned toads legs on the batta, add cheese and bake once more."), true);
                    } else if batta_menu == 2 {
                        ActionSender::send_box(player, &s("@yel@Worm batta% %Make some gnome batta dough from the Gianne dough% %Bake the gnome batta, mix some gnomespice with a king worm% %Place the seasoned worm on the batta, add cheese and bake once more% %Remove from oven and finish with a sprinkle of equaleaves...yum."), true);
                    } else if batta_menu == 3 {
                        ActionSender::send_box(player, &s("@yel@Fruit batta% %Make some gnome batta dough from the Gianne dough% %Bake the gnome batta and remove from oven, then lay four sprigs of equa leaves on the batta and bake once more% %Add chunks of pineapple, orange and lime then finish with a sprinkle of gnomespice."), true);
                    } else if batta_menu == 4 {
                        ActionSender::send_box(player, &s("@yel@Veg Batta% %Make some gnome batta dough from the Gianne dough% %Bake the gnome batta then add an onion, two tomatos, one cabbage and some dwellberrys, next place the batta in the oven% %Add some cheese and place in the oven once more% %To finish add a sprinkle of equa leaves."), true);
                    }
                } else if menu == 1 {
                    let bakes_menu: i32 = Functions::multi(player, &arr!([s("choc bomb"), s("veg ball"), s("wormhole"), s("tangled toads legs")])).await;
                    if bakes_menu == 0 {
                        ActionSender::send_box(player, &s("@yel@Choc bomb% %Make some gnomebowl dough from the Gianne dough% %Bake the gnome bowl% %Add to the gnomebowl four bars of chocolate and one sprig of equaleaves% %Bake the gnome bowl in an oven% %Next add two portions of cream and finish with a sprinkle of chocolate dust."), true);
                    } else if bakes_menu == 1 {
                        ActionSender::send_box(player, &s("@yel@Vegball% %Make some gnomebowl dough from the Gianne dough% %Bake the gnomebowl% %Add two onions,two potatoes and some gnome spice% %Bake the gnomebowl once more% %To finish sprinkle with equaleaves"), true);
                    } else if bakes_menu == 2 {
                        ActionSender::send_box(player, &s("@yel@Worm hole% %Make some gnomebowl dough from the Gianne dough% %Bake the gnomebowl% %Add six king worms, two onions and some gnome spice% %Bake the gnomebowl once more% %To finish sprinkle with equaleaves"), true);
                    } else if bakes_menu == 3 {
                        ActionSender::send_box(player, &s("@yel@Tangled toads legs% %Make some gnomebowl dough from the Gianne dough% %Bake the gnomebowl% %Add two portions of cheese, five pairs of toad's legs, two sprigs of equa leaves, some dwell berries and two sprinkle's of gnomespice% %Bake the gnomebowl once more"), true);
                    }
                } else if menu == 2 {
                    let crunchies_menu: i32 = Functions::multi(player, &arr!([s("choc crunchies"), s("worm crunchies"), s("toad crunchies"), s("spice crunchies")])).await;
                    if crunchies_menu == 0 {
                        ActionSender::send_box(player, &s("@yel@choc crunchies% %Mix some gnome spice and two bars of chocolate with the Gianne dough% %Use dough to make gnomecrunchie dough% %Bake in oven% %Add of sprinkle of chocolate dust"), true);
                    } else if crunchies_menu == 1 {
                        ActionSender::send_box(player, &s("@yel@worm crunchies% %Mix some gnome spice, two king worms and some equa leaves with the Gianne dough% %Use dough to make gnomecrunchie dough% %Bake in oven% %Add of sprinkle of gnome spice"), true);
                    } else if crunchies_menu == 2 {
                        ActionSender::send_box(player, &s("@yel@toad crunchies% %Mix some gnome spice and two pair's of toads legs with the Gianne dough% %Use dough to make gnomecrunchie dough% %Bake in oven% %Add of sprinkle of equa leaves"), true);
                    } else if crunchies_menu == 3 {
                        ActionSender::send_box(player, &s("@yel@spice crunchies% %Mix three sprinkles of gnomespice and two sprigs of equa leaves with Gianne dough% %Use dough to make gnomecrunchie dough% %Bake in oven% %Add of sprinkle of gnome spice"), true);
                    }
                }
            }
        })
    }
    pub fn on_drop_obj<'a>(&'a self, player: &'a Player, inv_index: Option<i32>, item: &'a Item, from_inventory: Option<bool>) -> Later<'a, ()> {
        Box::pin(async move {
            if item.get_catalog_id() == ItemId::GNOMECRUNCHIE.id() || item.get_catalog_id() == ItemId::GNOMEBOWL.id() || item.get_catalog_id() == ItemId::GNOMEBATTA.id() {
                Functions::reset_gnome_cooking(player);
            }
        })
    }
    pub fn block_drop_obj(&self, player: &Player, inv_index: Option<i32>, item: &Item, from_inventory: Option<bool>) -> bool {
        return false;
    }
    pub fn start_gnome_restaurant<'a>(&'a self, player: &'a Player, npc: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::say_3(player, npc, &arr!([s("hello")])).await;
            Functions::npcsay(player, npc, &arr!([s("well hello there,you hungry.."), s("you come to the right place"), s("eat green, eat gnome cruisine"), s("my waiter will be glad to take your order")])).await;
            Functions::say_3(player, npc, &arr!([s("thanks")])).await;
            Functions::npcsay(player, npc, &arr!([s("on the other hand if you looking for some work"), s("i have a cook's position available")])).await;
            let menu: i32 = Functions::multi_3(player, npc, &arr!([s("no thanks i'm no cook"), s("ok i'll give it a go")])).await;
            if menu == 0 {
                Functions::npcsay(player, npc, &arr!([s("in that case please, eat and enjoy")])).await;
            } else if menu == 1 {
                Functions::npcsay(player, npc, &arr!([s("well that's great"), s("of course i'll have to see what you're like first"), s("here, have a look at our menu")])).await;
                player.message(&s("Aluft gives you a cook book"));
                Functions::give(player, ItemId::GIANNE_COOK_BOOK.id(), 1);
                player.get_cache().set(&s("gnome_cooking"), 1);
                Functions::npcsay(player, npc, &arr!([s("when you've had a look come back..."), s("... and i'll let you prepare a few dishes")])).await;
                Functions::say_3(player, npc, &arr!([s("good stuff")])).await;
            }
        })
    }
    pub fn assign_cheese_tomato_batta<'a>(&'a self, player: &'a Player, npc: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::say_3(player, npc, &arr!([s("hi mr gianne")])).await;
            Functions::npcsay(player, npc, &arr!([s("hello my good friend"), s("what did you think")])).await;
            Functions::say_3(player, npc, &arr!([s("I'm not too sure about toads legs")])).await;
            Functions::npcsay(player, npc, &arr!([s("they're a gnome delicacy, you'll love them"), s("but we'll start with something simple"), s("can you make me a cheese and tomato gnome batta")])).await;
            Functions::npcsay(player, npc, &arr!([s("here's what you need")])).await;
            Functions::mes(&arr!([s("aluft gives you one tomato, some cheese...")]));
            Functions::delay_1(2).await;
            Functions::give(player, ItemId::TOMATO.id(), 1);
            Functions::give(player, ItemId::CHEESE.id(), 1);
            player.message(&s("...some equa leaves and some plain dough"));
            Functions::give(player, ItemId::EQUA_LEAVES.id(), 1);
            Functions::give(player, ItemId::GIANNE_DOUGH.id(), 1);
            player.get_cache().set(&s("gnome_cooking"), 2);
            Functions::say_3(player, npc, &arr!([s("thanks")])).await;
            Functions::npcsay(player, npc, &arr!([s("Let me know how you get on")])).await;
        })
    }
    pub fn assign_chocolate_bomb<'a>(&'a self, player: &'a Player, npc: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::say_3(player, npc, &arr!([s("no problem, it was easy")])).await;
            Functions::mes(&arr!([s("you give aluft the gnome batta")]));
            Functions::delay_1(3).await;
            player.get_carried_items().remove(&Item::new(ItemId::CHEESE_AND_TOMATO_BATTA.id()));
            player.message(&s("he takes a bite"));
            Functions::npcsay(player, npc, &arr!([s("not bad...not bad at all"), s("ok now for something a little harder"), s("try and make me a choc bomb.. they're my favorite"), s("here's what you need")])).await;
            Functions::mes(&arr!([s("aluft gives you four bars of chocolate")]));
            Functions::delay_1(2).await;
            Functions::give(player, ItemId::CHOCOLATE_BAR.id(), 4);
            Functions::mes(&arr!([s("some equa leaves, some chocolate dust...")]));
            Functions::delay_1(2).await;
            Functions::give(player, ItemId::EQUA_LEAVES.id(), 1);
            Functions::give(player, ItemId::CHOCOLATE_DUST.id(), 1);
            player.message(&s("...some gianne dough and some cream"));
            Functions::give(player, ItemId::GIANNE_DOUGH.id(), 1);
            Functions::give(player, ItemId::CREAM.id(), 2);
            Functions::say_3(player, npc, &arr!([s("ok aluft, i'll be back soon")])).await;
            Functions::npcsay(player, npc, &arr!([s("good stuff")])).await;
            player.get_cache().set(&s("gnome_cooking"), 3);
        })
    }
    pub fn assign_toad_batta<'a>(&'a self, player: &'a Player, npc: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::say_3(player, npc, &arr!([s("here you go")])).await;
            player.get_carried_items().remove(&Item::new(ItemId::CHOCOLATE_BOMB.id()));
            Functions::mes(&arr!([s("you give aluft the choc bomb")]));
            Functions::delay_1(2).await;
            player.message(&s("he takes a bite"));
            Functions::npcsay(player, npc, &arr!([s("yes, yes, yes, that's superb"), s("i'm really impressed")])).await;
            Functions::say_3(player, npc, &arr!([s("i'm glad")])).await;
            Functions::npcsay(player, npc, &arr!([s("ok then, now can you make me a toad batta"), s("here's what you need")])).await;
            Functions::give(player, ItemId::GIANNE_DOUGH.id(), 1);
            Functions::give(player, ItemId::EQUA_LEAVES.id(), 1);
            Functions::give(player, ItemId::GNOME_SPICE.id(), 1);
            Functions::mes(&arr!([s("mr gianne gives you some dough, some equaleaves...")]));
            Functions::delay_1(3).await;
            player.message(&s("...and some gnome spice"));
            Functions::npcsay(player, npc, &arr!([s("i'm afraid all are toads legs are served fresh")])).await;
            Functions::say_3(player, npc, &arr!([s("nice!")])).await;
            Functions::npcsay(player, npc, &arr!([s("so you'll need to go to the swamp on ground level"), s("and catch a toad"), s("let me know when the batta's ready")])).await;
            player.get_cache().set(&s("gnome_cooking"), 4);
        })
    }
    pub fn assign_worm_hole<'a>(&'a self, player: &'a Player, npc: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::say_3(player, npc, &arr!([s("here you go, easy")])).await;
            Functions::mes(&arr!([s("you give mr gianne the toad batta")]));
            Functions::delay_1(3).await;
            player.get_carried_items().remove(&Item::new(ItemId::TOAD_BATTA.id()));
            player.message(&s("he takes a bite"));
            Functions::npcsay(player, npc, &arr!([s("ooh, that's some good toad"), s("very nice"), s("let's see if you can make a worm hole")])).await;
            Functions::say_3(player, npc, &arr!([s("a wormhole?")])).await;
            Functions::npcsay(player, npc, &arr!([s("yes, it's in the cooking guide i gave you"), s("you'll have to get the worms from the swamp"), s("but here's everything else you'll need"), s("let me know when your done")])).await;
            Functions::give(player, ItemId::GIANNE_DOUGH.id(), 1);
            Functions::give(player, ItemId::ONION.id(), 2);
            Functions::give(player, ItemId::EQUA_LEAVES.id(), 1);
            player.get_cache().set(&s("gnome_cooking"), 5);
        })
    }
    pub fn assign_toad_crunchies<'a>(&'a self, player: &'a Player, npc: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::say_3(player, npc, &arr!([s("here, see what you think")])).await;
            Functions::mes(&arr!([s("you give mr gianne the worm hole")]));
            Functions::delay_1(3).await;
            player.get_carried_items().remove(&Item::new(ItemId::WORM_HOLE.id()));
            player.message(&s("he takes a bite"));
            Functions::npcsay(player, npc, &arr!([s("hmm, that's actually really good"), s("how about you make me some toad crunchies for desert"), s("then i'll decide whether i can take you on")])).await;
            Functions::say_3(player, npc, &arr!([s("toad crunchies?")])).await;
            Functions::npcsay(player, npc, &arr!([s("that's right, here's all you need"), s("except the toad")])).await;
            Functions::give(player, ItemId::GIANNE_DOUGH.id(), 1);
            Functions::give(player, ItemId::EQUA_LEAVES.id(), 1);
            player.message(&s("mr gianne gives you some gianne dough and some equa leaves"));
            Functions::npcsay(player, npc, &arr!([s("let me know when your done")])).await;
            player.get_cache().set(&s("gnome_cooking"), 6);
        })
    }
    pub fn complete_gnome_restaurant<'a>(&'a self, player: &'a Player, npc: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::say_3(player, npc, &arr!([s("here, try it")])).await;
            Functions::mes(&arr!([s("you give mr gianne the toad crunchie")]));
            Functions::delay_1(3).await;
            player.get_carried_items().remove(&Item::new(ItemId::TOAD_CRUNCHIES.id()));
            player.message(&s("he takes a bite"));
            Functions::npcsay(player, npc, &arr!([s("well for a human you certainly can cook"), s("i'd love to have you on the team"), s("if you ever want to make some money"), s("or want to improve your cooking skills just come and see me"), s("i'll tell you what meals i need, and if you can, you make them")])).await;
            Functions::say_3(player, npc, &arr!([s("what about ingredients?")])).await;
            Functions::npcsay(player, npc, &arr!([s("well you know where to find toads and worms"), s("you can buy the rest from hudo glenfad the grocer"), s("i'll always pay you much more for the meal than you paid for the ingredients"), s("and it's a great way to improve your cooking skills")])).await;
            player.get_cache().set(&s("gnome_cooking"), 7);
        })
    }
}
