// Translated from com.openrsc.server.plugins.authentic.quests.members.DwarfCannon by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub DwarfCannon(DwarfCannonFields): AbstractShop, "com.openrsc.server.plugins.authentic.quests.members.DwarfCannon" [QuestInterface, TakeObjTrigger, TalkNpcTrigger, OpBoundTrigger, OpLocTrigger] {
        shop: Shop,
    }
    methods {
        QUEST_INTERFACE_GET_QUEST_ID: fn(&Obj) -> i32 = |this| DwarfCannon::of(this).get_quest_id();
        QUEST_INTERFACE_GET_QUEST_NAME: fn(&Obj) -> Str = |this| DwarfCannon::of(this).get_quest_name();
        QUEST_INTERFACE_GET_QUEST_POINTS: fn(&Obj) -> i32 = |this| DwarfCannon::of(this).get_quest_points();
        ABSTRACT_SHOP_GET_SHOPS: fn(&Obj, &World) -> Array<Shop> = |this, world| DwarfCannon::of(this).get_shops(world);
        ABSTRACT_SHOP_IS_MEMBERS: fn(&Obj) -> bool = |this| DwarfCannon::of(this).is_members();
        QUEST_INTERFACE_IS_MEMBERS: fn(&Obj) -> bool = |this| DwarfCannon::of(this).is_members();
        ABSTRACT_SHOP_GET_SHOP: fn(&Obj) -> Shop = |this| DwarfCannon::of(this).get_shop();
        QUEST_INTERFACE_HANDLE_REWARD: for<'b> fn(&'b Obj, &'b Player) -> Later<'b, ()> = |this, player| DwarfCannon::of(this).handle_reward(player);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, npc| DwarfCannon::of(this).block_talk_npc(player, npc);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| DwarfCannon::of(this).on_talk_npc(player, n);
        OP_BOUND_TRIGGER_BLOCK_OP_BOUND: fn(&Obj, &Player, &GameObject, Option<i32>) -> bool = |this, player, obj, click| DwarfCannon::of(this).block_op_bound(player, obj, click);
        OP_BOUND_TRIGGER_ON_OP_BOUND: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, Option<i32>) -> Later<'b, ()> = |this, player, obj, click| DwarfCannon::of(this).on_op_bound(player, obj, click);
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| DwarfCannon::of(this).block_op_loc(player, obj, command);
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, command| DwarfCannon::of(this).on_op_loc(player, obj, command);
        TAKE_OBJ_TRIGGER_BLOCK_TAKE_OBJ: fn(&Obj, &Player, &GroundItem) -> bool = |this, player, i| DwarfCannon::of(this).block_take_obj(player, i);
        TAKE_OBJ_TRIGGER_ON_TAKE_OBJ: for<'b> fn(&'b Obj, &'b Player, &'b GroundItem) -> Later<'b, ()> = |this, player, i| DwarfCannon::of(this).on_take_obj(player, i);
    }
}

impl DwarfCannon {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractShop::init(self);
        self.f().shop.set(Shop::new_6(false, 3000, 100, 70, 2, &arr!([Item::new_int_int(ItemId::DWARF_CANNON_BASE.id(), 3), Item::new_int_int(ItemId::DWARF_CANNON_STAND.id(), 3), Item::new_int_int(ItemId::DWARF_CANNON_BARRELS.id(), 3), Item::new_int_int(ItemId::DWARF_CANNON_FURNACE.id(), 3), Item::new_int_int(ItemId::INSTRUCTION_MANUAL.id(), 7), Item::new_int_int(ItemId::CANNON_AMMO_MOULD.id(), 7)])));
    }
    pub fn get_quest_id(&self) -> i32 {
        return ServerConstantsQuests::DWARF_CANNON;
    }
    pub fn get_quest_name(&self) -> Str {
        return s("Dwarf Cannon (members)");
    }
    pub fn get_quest_points(&self) -> i32 {
        return Quest::DWARF_CANNON().get().reward().get_quest_points();
    }
    pub fn get_shops(&self, world: &World) -> Array<Shop> {
        return arr!([self.f().shop.get()]);
    }
    pub fn is_members(&self) -> bool {
        return true;
    }
    pub fn get_shop(&self) -> Shop {
        return self.f().shop.get();
    }
    pub fn handle_reward<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            let reward: QuestReward = Quest::DWARF_CANNON().get().reward();
            for xp_reward in reward.get_xp_rewards().each() {
                Functions::inc_stat(player, xp_reward.get_skill().id(), Some(xp_reward.get_base_xp()), Some(xp_reward.get_var_xp()));
            }
            Functions::inc_qp(player, Some(reward.get_quest_points()), true);
            Functions::mes(&arr!([s("well done")]));
            Functions::delay_1(3).await;
            Functions::mes(&arr!([s("you have completed the dwarf cannon quest")]));
            Functions::delay_1(3).await;
        })
    }
    pub fn block_talk_npc(&self, player: &Player, npc: &Npc) -> bool {
        return npc.get_id() == NpcId::DWARF_COMMANDER.id() || npc.get_id() == NpcId::DWARF_CANNON_ENGINEER.id() || npc.get_id() == NpcId::DWARF_NEAR_COMMANDER.id();
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::DWARF_CANNON_ENGINEER.id() {
                match player.get_quest_stage_questinterface(&self.up()) {
                    5 => {
                        Functions::say_3(player, n, &arr!([s("hello there")])).await;
                        Functions::npcsay(player, n, &arr!([s("can i help you?")])).await;
                        Functions::say_3(player, n, &arr!([s("the Dwarf commander sent me, he's having trouble with his cannon")])).await;
                        Functions::npcsay(player, n, &arr!([s("of course, we forgot to send the ammo mould")])).await;
                        Functions::say_3(player, n, &arr!([s("it fires a mould?")])).await;
                        Functions::npcsay(player, n, &arr!([s("don't be silly, the ammo's made by using a mould"), s("here, take these to him, the instructions explain everthing")])).await;
                        Functions::say_3(player, n, &arr!([s("that's great, thanks")])).await;
                        Functions::npcsay(player, n, &arr!([s("thank you adventurer, the dwarf black guard will remember this")])).await;
                        Functions::mes(&arr!([s("the Cannon engineer gives you some notes and a mould")]));
                        Functions::delay_1(3).await;
                        Functions::give(player, ItemId::NULODIONS_NOTES.id(), 1);
                        Functions::give(player, ItemId::CANNON_AMMO_MOULD.id(), 1);
                        player.get_cache().store(&s("spoken_nulodion"), Some(true));
                        player.update_quest_stage(self.get_quest_id(), 6);
                    }
                    6 => {
                        Functions::say_3(player, n, &arr!([s("hello again")])).await;
                        if !player.get_carried_items().has_catalog_id_2(ItemId::NULODIONS_NOTES.id(), &Optional::<Option<bool>>::empty()) {
                            Functions::say_3(player, n, &arr!([s("i've lost the notes")])).await;
                            Functions::npcsay(player, n, &arr!([s("here take these")])).await;
                            Functions::mes(&arr!([s("the Cannon engineer gives you some more notes")]));
                            Functions::delay_1(3).await;
                            Functions::give(player, ItemId::NULODIONS_NOTES.id(), 1);
                        }
                        if !player.get_carried_items().has_catalog_id_2(ItemId::CANNON_AMMO_MOULD.id(), &Optional::<Option<bool>>::empty()) {
                            Functions::say_3(player, n, &arr!([s("i've lost the cannon ball mould")])).await;
                            Functions::npcsay(player, n, &arr!([s("deary me, you are trouble"), s("here take this one")])).await;
                            Functions::say_3(player, n, &arr!([s("the Cannon engineer gives you another mould")])).await;
                            Functions::give(player, ItemId::CANNON_AMMO_MOULD.id(), 1);
                        }
                        Functions::npcsay(player, n, &arr!([s("so has the commander figured out how to work the cannon?")])).await;
                        Functions::say_3(player, n, &arr!([s("not yet, but i'm sure he will")])).await;
                        Functions::npcsay(player, n, &arr!([s("if you can get those items to him it'll help")])).await;
                    }
                    -1 => {
                        Functions::say_3(player, n, &arr!([s("hello")])).await;
                        Functions::npcsay(player, n, &arr!([s("hello traveller, how's things?")])).await;
                        Functions::say_3(player, n, &arr!([s("not bad thanks, yourself?")])).await;
                        Functions::npcsay(player, n, &arr!([s("i'm good, just working hard as usual")])).await;
                        let complete_menu: i32 = Functions::multi_3(player, n, &arr!([s("i was hoping you might sell me a cannon?"), s("well, take care of yourself then"), s("i want to know more about the cannon?"), s("i've lost my cannon")])).await;
                        if complete_menu == 0 {
                            Functions::npcsay(player, n, &arr!([s("hmmm"), s("i shouldn't really, but as you helped us so much"), s("well, i could sort something out"), s("i'll warn you though, they don't come cheap")])).await;
                            Functions::say_3(player, n, &arr!([s("how much?")])).await;
                            Functions::npcsay(player, n, &arr!([s("for the full set up.. 750 000 coins"), s("or i can sell you the seperate parts for 200 000 each")])).await;
                            Functions::say_3(player, n, &arr!([s("that's not cheap")])).await;
                            let cannon: i32 = Functions::multi_3(player, n, &arr!([s("ok, i'll take a cannon please"), s("can i look at the seperate parts please"), s("sorry, that's too much for me"), s("have you any ammo or instructions to sell?")])).await;
                            if cannon == 0 {
                                Functions::npcsay(player, n, &arr!([s("ok then, but keep it quiet..")])).await;
                                Functions::npcsay(player, n, &arr!([s("this thing's top secret")])).await;
                                if player.get_carried_items().has_catalog_id_2(ItemId::DWARF_CANNON_BASE.id(), &Optional::<Option<bool>>::empty()) || player.get_carried_items().has_catalog_id_2(ItemId::DWARF_CANNON_STAND.id(), &Optional::<Option<bool>>::empty()) || player.get_carried_items().has_catalog_id_2(ItemId::DWARF_CANNON_BARRELS.id(), &Optional::<Option<bool>>::empty()) || player.get_carried_items().has_catalog_id_2(ItemId::DWARF_CANNON_FURNACE.id(), &Optional::<Option<bool>>::empty()) || player.get_cache().has_key(&s("has_cannon")) {
                                    Functions::npcsay(player, n, &arr!([s("wait a moment, our records show you already own some cannon equipment"), s("i'm afraid you can only have one set at a time")])).await;
                                    return;
                                }
                                if player.get_carried_items().get_inventory().count_id(ItemId::COINS.id()) >= 750000 {
                                    Functions::mes(&arr!([s("you give the Cannon engineer 750 000 coins")]));
                                    Functions::delay_1(3).await;
                                    player.get_carried_items().remove(&Item::new_int_int(ItemId::COINS.id(), 750000));
                                    Functions::mes(&arr!([s("he gives you the four parts that make the cannon")]));
                                    Functions::delay_1(3).await;
                                    Functions::give(player, ItemId::DWARF_CANNON_BASE.id(), 1);
                                    Functions::give(player, ItemId::DWARF_CANNON_STAND.id(), 1);
                                    Functions::give(player, ItemId::DWARF_CANNON_BARRELS.id(), 1);
                                    Functions::give(player, ItemId::DWARF_CANNON_FURNACE.id(), 1);
                                    Functions::mes(&arr!([s("a ammo mould and an instruction manual")]));
                                    Functions::delay_1(3).await;
                                    Functions::give(player, ItemId::CANNON_AMMO_MOULD.id(), 1);
                                    Functions::give(player, ItemId::INSTRUCTION_MANUAL.id(), 1);
                                    Functions::npcsay(player, n, &arr!([s("there you go, you be carefull with that thing")])).await;
                                    Functions::say_3(player, n, &arr!([s("will do, take care mate")])).await;
                                    Functions::npcsay(player, n, &arr!([s("take care adventurer")])).await;
                                } else {
                                    Functions::say_3(player, n, &arr!([s("oops, i don't have enough money")])).await;
                                    Functions::npcsay(player, n, &arr!([s("sorry, i can't go any lower than that")])).await;
                                }
                            } else if cannon == 1 {
                                Functions::npcsay(player, n, &arr!([s("of course!")])).await;
                                player.set_accessing_shop(&self.f().shop.get());
                                ActionSender::show_shop(player, &self.f().shop.get());
                            } else if cannon == 2 {
                                Functions::npcsay(player, n, &arr!([s("fair enough, it's too much for most of us")])).await;
                            } else if cannon == 3 {
                                Functions::npcsay(player, n, &arr!([s("yes, of course")])).await;
                                player.set_accessing_shop(&self.f().shop.get());
                                ActionSender::show_shop(player, &self.f().shop.get());
                            }
                        } else if complete_menu == 1 {
                        } else if complete_menu == 2 {
                            Functions::npcsay(player, n, &arr!([s("there's only so much i can tell you adventurer"), s("we've been working on this little beauty for some time now")])).await;
                            Functions::say_3(player, n, &arr!([s("is it effective?")])).await;
                            Functions::npcsay(player, n, &arr!([s("in short bursts it's very effective, the most destructive weapon to date"), s("the cannon automatically targets monsters close by"), s("you just have to make the ammo and let rip")])).await;
                        } else if complete_menu == 3 {
                            if player.get_cache().has_key(&s("cannon_stage")) && player.get_cache().has_key(&s("cannon_x")) && player.get_cache().has_key(&s("cannon_y")) {
                                Functions::npcsay(player, n, &arr!([s("that's unfortunate...but don't worry, i can sort you out")])).await;
                                let cannon_x: i32 = player.get_cache().get_int(&s("cannon_x"));
                                let cannon_y: i32 = player.get_cache().get_int(&s("cannon_y"));
                                let cannon: GameObject = player.get_world().get_region_manager().get_region_2(cannon_x, cannon_y).get_game_object_2(&Point::new(cannon_x, cannon_y), player);
                                if cannon.is_null() || !DataConversions::in_array(&Cannon::cannonObjectIDs().get(), cannon.get_id()) {
                                    Functions::mes(&arr!([s("the dwarf gives you a new cannon")]));
                                    Functions::delay_1(3).await;
                                    Functions::npcsay(player, n, &arr!([s("keep that quite or i'll be in real trouble")])).await;
                                    Functions::say_3(player, n, &arr!([s("thanks alot")])).await;
                                    Functions::npcsay(player, n, &arr!([s("no worries")])).await;
                                    let cannon_stage: i32 = player.get_cache().get_int(&s("cannon_stage"));
                                    match cannon_stage {
                                        1 => {
                                            player.get_carried_items().get_inventory().add(&Item::new(ItemId::DWARF_CANNON_BASE.id()));
                                        }
                                        2 => {
                                            player.get_carried_items().get_inventory().add(&Item::new(ItemId::DWARF_CANNON_BASE.id()));
                                            player.get_carried_items().get_inventory().add(&Item::new(ItemId::DWARF_CANNON_STAND.id()));
                                        }
                                        3 => {
                                            player.get_carried_items().get_inventory().add(&Item::new(ItemId::DWARF_CANNON_BASE.id()));
                                            player.get_carried_items().get_inventory().add(&Item::new(ItemId::DWARF_CANNON_STAND.id()));
                                            player.get_carried_items().get_inventory().add(&Item::new(ItemId::DWARF_CANNON_BARRELS.id()));
                                        }
                                        4 => {
                                            player.get_carried_items().get_inventory().add(&Item::new(ItemId::DWARF_CANNON_BASE.id()));
                                            player.get_carried_items().get_inventory().add(&Item::new(ItemId::DWARF_CANNON_STAND.id()));
                                            player.get_carried_items().get_inventory().add(&Item::new(ItemId::DWARF_CANNON_BARRELS.id()));
                                            player.get_carried_items().get_inventory().add(&Item::new(ItemId::DWARF_CANNON_FURNACE.id()));
                                        }
                                        _ => {}
                                    }
                                    player.get_cache().remove(&s("cannon_stage"));
                                    player.get_cache().remove(&s("cannon_x"));
                                    player.get_cache().remove(&s("cannon_y"));
                                    player.get_cache().remove(&s("has_cannon"));
                                } else {
                                    Functions::npcsay(player, n, &arr!([s("oh dear, i'm only allowed to replace cannons..."), s("...that were stolen in action"), s("i'm sorry but you'll have to buy a new set")])).await;
                                }
                            } else {
                                Functions::npcsay(player, n, &arr!([s("that's unfortunate...but don't worry, i can sort you out")])).await;
                                Functions::npcsay(player, n, &arr!([s("oh dear, i'm only allowed to replace cannons..."), s("...that were stolen in action"), s("i'm sorry but you'll have to buy a new set")])).await;
                            }
                        }
                    }
                    _ => {}
                }
            } else if n.get_id() == NpcId::DWARF_COMMANDER.id() {
                match player.get_quest_stage_questinterface(&self.up()) {
                    0 => {
                        Functions::say_3(player, n, &arr!([s("hello")])).await;
                        Functions::npcsay(player, n, &arr!([s("hello traveller, i'm pleased to see you"), s("we were hoping to find an extra pair of hands"), s("that's if you don't mind helping?")])).await;
                        Functions::say_3(player, n, &arr!([s("why, what's wrong?")])).await;
                        Functions::npcsay(player, n, &arr!([s("as part of the dwarven black guard.."), s("...it is our duty to protect these mines"), s("but we just don't have the man power"), s("could you help?")])).await;
                        let first: i32 = Functions::multi_3(player, n, &arr!([s("i'm sorry, i'm too busy mining"), s("yeah, i'd love to help")])).await;
                        if first == 0 {
                            Functions::npcsay(player, n, &arr!([s("ok then, we'll have find someone else")])).await;
                        } else if first == 1 {
                            Functions::npcsay(player, n, &arr!([s("thankyou, we have no time to waste"), s("the goblins have been attacking from the forests to the south"), s("they manage to get through the broken railings"), s("could you please replace them with these new ones")])).await;
                            Functions::say_3(player, n, &arr!([s("sounds easy enough")])).await;
                            Functions::mes(&arr!([s("the Dwarf commander gives you six railings")]));
                            Functions::delay_1(3).await;
                            Functions::give(player, ItemId::RAILING_DWARF_CANNON.id(), 6);
                            Functions::npcsay(player, n, &arr!([s("let me know once you've fixed the railings")])).await;
                            Functions::say_3(player, n, &arr!([s("ok , commander")])).await;
                            player.update_quest_stage(self.get_quest_id(), 1);
                        }
                    }
                    1 => {
                        Functions::say_3(player, n, &arr!([s("hello")])).await;
                        Functions::npcsay(player, n, &arr!([s("hello again traveller"), s("how are you doing with those railings?")])).await;
                        Functions::say_3(player, n, &arr!([s("i'm getting there")])).await;
                        if player.get_cache().has_key(&s("railone")) && player.get_cache().has_key(&s("railtwo")) && player.get_cache().has_key(&s("railthree")) && player.get_cache().has_key(&s("railfour")) && player.get_cache().has_key(&s("railfive")) && player.get_cache().has_key(&s("railsix")) {
                            Functions::npcsay(player, n, &arr!([s("the goblins seemed to have stopped getting in"), s("i think you've done the job")])).await;
                            Functions::say_3(player, n, &arr!([s("good stuff")])).await;
                            Functions::npcsay(player, n, &arr!([s("could you do me one more favour?"), s("i need you to go check up on a guard"), s("he should be in the black guard watch tower just to the south of here"), s("he should have reported in by now")])).await;
                            Functions::say_3(player, n, &arr!([s("ok, i'll see what i can find out")])).await;
                            Functions::npcsay(player, n, &arr!([s("thanks traveller")])).await;
                            player.update_quest_stage(self.get_quest_id(), 2);
                            player.get_cache().remove(&s("railone"));
                            player.get_cache().remove(&s("railtwo"));
                            player.get_cache().remove(&s("railthree"));
                            player.get_cache().remove(&s("railfour"));
                            player.get_cache().remove(&s("railfive"));
                            player.get_cache().remove(&s("railsix"));
                        } else {
                            Functions::npcsay(player, n, &arr!([s("the goblins are still getting in"), s("so there must still be some broken railings")])).await;
                            Functions::say_3(player, n, &arr!([s("don't worry, i'll find them soon enough")])).await;
                            if !player.get_carried_items().has_catalog_id_2(ItemId::RAILING_DWARF_CANNON.id(), &Optional::of(&Some(false))) {
                                Functions::say_3(player, n, &arr!([s("but i'm out of railings")])).await;
                                Functions::npcsay(player, n, &arr!([s("ok, we've got plenty")])).await;
                                Functions::mes(&arr!([s("the Dwarf commander gives you another railing")]));
                                Functions::delay_1(3).await;
                                Functions::give(player, ItemId::RAILING_DWARF_CANNON.id(), 1);
                            }
                        }
                    }
                    2 => {
                        Functions::say_3(player, n, &arr!([s("hello")])).await;
                        if player.get_cache().has_key(&s("grabed_dwarf_remains")) {
                            Functions::npcsay(player, n, &arr!([s("have you been to the watch tower yet?")])).await;
                            Functions::say_3(player, n, &arr!([s("yes, i went up but there was no one")])).await;
                            Functions::npcsay(player, n, &arr!([s("that's strange, gilob never leaves his post")])).await;
                            if player.get_carried_items().has_catalog_id_2(ItemId::DWARF_REMAINS.id(), &Optional::of(&Some(false))) {
                                Functions::say_3(player, n, &arr!([s("i may have some bad news for you commander")])).await;
                                Functions::mes(&arr!([s("you show the Dwarf commander the remains")]));
                                Functions::delay_1(3).await;
                                Functions::npcsay(player, n, &arr!([s("what's this?, oh no , it can't be!")])).await;
                                Functions::say_3(player, n, &arr!([s("i'm sorry, it looks like the goblins got him")])).await;
                                Functions::npcsay(player, n, &arr!([s("noooo... those..those animals"), s("but where's gilobs son?, he was also there")])).await;
                                Functions::say_3(player, n, &arr!([s("the goblins must have taken him")])).await;
                                Functions::npcsay(player, n, &arr!([s("please traveller, seek out the goblins base.."), s("...and return the lad to us"), s("they must sleep somewhere!")])).await;
                                Functions::say_3(player, n, &arr!([s("ok, i'll see if i can find their hide out")])).await;
                                player.get_carried_items().remove(&Item::new(ItemId::DWARF_REMAINS.id()));
                                player.update_quest_stage(self.get_quest_id(), 3);
                                player.get_cache().remove(&s("grabed_dwarf_remains"));
                            } else {
                                Functions::npcsay(player, n, &arr!([s("his son was also with him, its too strange"), s("can you return and look for clues?")])).await;
                                Functions::say_3(player, n, &arr!([s("ok then")])).await;
                            }
                        } else {
                            Functions::npcsay(player, n, &arr!([s("hello, any news from the watch man?")])).await;
                            Functions::say_3(player, n, &arr!([s("not yet")])).await;
                            Functions::npcsay(player, n, &arr!([s("well, as quick as you can then")])).await;
                        }
                    }
                    3 => {
                        if player.get_cache().has_key(&s("savedlollk")) {
                            Functions::say_3(player, n, &arr!([s("hello, has lollk returned yet?")])).await;
                            Functions::npcsay(player, n, &arr!([s("he has, and i thank you from the bottom of my heart.."), s("...with out you he'd be goblin barbecue")])).await;
                            Functions::say_3(player, n, &arr!([s("always a pleasure to help")])).await;
                            Functions::npcsay(player, n, &arr!([s("in that case i have one more favour to ask you"), s("as you've seen, our defences are too weak against those goblins"), s("the black guard have sent us a cannon to help the situation")])).await;
                            Functions::say_3(player, n, &arr!([s("sounds good")])).await;
                            Functions::npcsay(player, n, &arr!([s("unfortunatly we're having trouble fixing the thing"), s("the cannon is stored in our shed"), s("if you could fix it, it would be a great help")])).await;
                            let gob_menu: i32 = Functions::multi_3(player, n, &arr!([s("ok, i'll see what i can do"), s("sorry, i've done enough for today")])).await;
                            if gob_menu == 0 {
                                Functions::npcsay(player, n, &arr!([s("that's great,you'll need this")])).await;
                                Functions::mes(&arr!([s("the Dwarf commander gives you a tool kit")]));
                                Functions::delay_1(3).await;
                                Functions::give(player, ItemId::TOOL_KIT.id(), 1);
                                Functions::npcsay(player, n, &arr!([s("let me know how you get on")])).await;
                                player.update_quest_stage(self.get_quest_id(), 4);
                                player.get_cache().remove(&s("savedlollk"));
                            } else if gob_menu == 1 {
                                Functions::npcsay(player, n, &arr!([s(" fair enough, take care traveller")])).await;
                            }
                            return;
                        }
                        Functions::say_3(player, n, &arr!([s("hello again")])).await;
                        Functions::npcsay(player, n, &arr!([s("traveller have you managed to find the goblins base?")])).await;
                        Functions::say_3(player, n, &arr!([s("not yet i'm afraid, but i'll keep looking")])).await;
                    }
                    4 => {
                        if player.get_cache().has_key(&s("cannon_complete")) {
                            Functions::say_3(player, n, &arr!([s("hello again")])).await;
                            Functions::npcsay(player, n, &arr!([s("hello there traveller, how's things?")])).await;
                            Functions::say_3(player, n, &arr!([s("well, i think i've done it, take a look")])).await;
                            Functions::npcsay(player, n, &arr!([s("really!")])).await;
                            Functions::mes(&arr!([s("the Dwarf commander pops into the shed to take a closer look")]));
                            Functions::delay_1(3).await;
                            Functions::npcsay(player, n, &arr!([s("well i don't believe it, it seems to be in working order")])).await;
                            Functions::say_3(player, n, &arr!([s("not bad for an adventurer")])).await;
                            Functions::npcsay(player, n, &arr!([s("not bad at all, your effort is appreciated my friend"), s("now, if i could only figure what the thing uses as ammo"), s("the black guard forgot to send instructions"), s("i know i said that was the last favour..but..")])).await;
                            Functions::say_3(player, n, &arr!([s("what now?")])).await;
                            Functions::npcsay(player, n, &arr!([s("i can't leave this post, could you go to the black guard.."), s("..base and find out what this thing actually shoots?")])).await;
                            let finale: i32 = Functions::multi_3(player, n, &arr!([s("sorry, i've really done enough"), s("ok then, just for you")])).await;
                            if finale == 0 {
                                Functions::npcsay(player, n, &arr!([s("fair enough")])).await;
                            } else if finale == 1 {
                                Functions::npcsay(player, n, &arr!([s("you're a good adventurer, we were lucky to find you"), s("the base is located just south of the ice mountain"), s("you'll need to speak to the dwarf Cannon engineer"), s("he's the weapons development chief for the black guard"), s("so if anyone knows how to fire that thing, it'll be him")])).await;
                                Functions::say_3(player, n, &arr!([s("ok, i'll see what i can do")])).await;
                                player.update_quest_stage(self.get_quest_id(), 5);
                                player.get_cache().remove(&s("cannon_complete"));
                            }
                            return;
                        }
                        Functions::npcsay(player, n, &arr!([s("how are doing in there bold adventurer?"), s("we've been trying our best with that thing"), s("but i just haven't got the patience")])).await;
                        Functions::say_3(player, n, &arr!([s("it's not an easy job, but i'm getting there")])).await;
                        Functions::npcsay(player, n, &arr!([s("good stuff, let me know if you have any luck"), s("if we manage to get that thing working..."), s("those goblins will be know trouble at all")])).await;
                        if !player.get_carried_items().has_catalog_id_2(ItemId::TOOL_KIT.id(), &Optional::of(&Some(false))) {
                            Functions::say_3(player, n, &arr!([s("i'm afraid i lost the tool kit")])).await;
                            Functions::npcsay(player, n, &arr!([s("that was silly, never mind, here you go")])).await;
                            Functions::mes(&arr!([s("the Dwarf commander gives you another tool kit")]));
                            Functions::delay_1(3).await;
                            Functions::give(player, ItemId::TOOL_KIT.id(), 1);
                        }
                    }
                    5 | 6 => {
                        if player.get_cache().has_key(&s("spoken_nulodion")) && player.get_carried_items().has_catalog_id_2(ItemId::NULODIONS_NOTES.id(), &Optional::of(&Some(false))) && player.get_carried_items().has_catalog_id_2(ItemId::CANNON_AMMO_MOULD.id(), &Optional::of(&Some(false))) {
                            Functions::say_3(player, n, &arr!([s("hi")])).await;
                            Functions::npcsay(player, n, &arr!([s("hello traveller, any word from the Cannon engineer?")])).await;
                            Functions::say_3(player, n, &arr!([s("yes, i have spoken to him"), s("he gave me these to give to you")])).await;
                            Functions::mes(&arr!([s("you hand the Dwarf commander the mould and the notes")]));
                            Functions::delay_1(3).await;
                            player.get_carried_items().remove(&Item::new(ItemId::NULODIONS_NOTES.id()));
                            player.get_carried_items().remove(&Item::new(ItemId::CANNON_AMMO_MOULD.id()));
                            Functions::npcsay(player, n, &arr!([s("aah, of course, we make the ammo"), s("this is great, now we will be able to defend ourselves"), s("i don't know how to thank you")])).await;
                            Functions::say_3(player, n, &arr!([s("you could give me a cannon")])).await;
                            Functions::npcsay(player, n, &arr!([s("hah, you'd be lucky, those things are worth a fortune"), s("hmmm, now i think about it the Cannon engineer may be able to help"), s("he controls production of the cannons"), s("he won't be able to give you one"), s("but for the right price, i'm sure he'll sell one to you")])).await;
                            Functions::say_3(player, n, &arr!([s("hmmm, sounds interesting")])).await;
                            Functions::npcsay(player, n, &arr!([s("take care of yourself traveller, and thanks again")])).await;
                            Functions::say_3(player, n, &arr!([s("you take care too")])).await;
                            player.get_cache().remove(&s("spoken_nulodion"));
                            player.send_quest_complete(ServerConstantsQuests::DWARF_CANNON).await;
                        } else if player.get_cache().has_key(&s("spoken_nulodion")) {
                            Functions::say_3(player, n, &arr!([s("hi")])).await;
                            Functions::npcsay(player, n, &arr!([s("hello traveller, any word from the Cannon engineer?")])).await;
                            Functions::say_3(player, n, &arr!([s("yes, i have spoken to him"), s("he gave me some items to give you..."), s("but i seem to have lost something")])).await;
                            Functions::npcsay(player, n, &arr!([s("if you could go back and get another, i'd appreciate it")])).await;
                            Functions::say_3(player, n, &arr!([s("ok then")])).await;
                        } else {
                            Functions::say_3(player, n, &arr!([s("hi again")])).await;
                            Functions::npcsay(player, n, &arr!([s("hello traveller"), s("any word from the Cannon engineer?")])).await;
                            Functions::say_3(player, n, &arr!([s("not yet")])).await;
                            Functions::npcsay(player, n, &arr!([s("the black guard camp is just south of the ice mountain"), s("the quicker we can get some ammo for this thing.."), s(".. the quicker those goblins will leave us be")])).await;
                            Functions::say_3(player, n, &arr!([s("i'll get to it")])).await;
                        }
                    }
                    -1 => {
                        Functions::say_3(player, n, &arr!([s("hello")])).await;
                        Functions::npcsay(player, n, &arr!([s("well, hello there, how you doing?")])).await;
                        Functions::say_3(player, n, &arr!([s("not bad, yourself?")])).await;
                        Functions::npcsay(player, n, &arr!([s("i'm great, the goblins can't get close with this cannon blasting at them")])).await;
                    }
                    _ => {}
                }
            } else if n.get_id() == NpcId::DWARF_NEAR_COMMANDER.id() {
                let selected: i32 = DataConversions::get_random().below(2);
                Functions::say_3(player, n, &arr!([s("hello\"")])).await;
                if selected == 0 {
                    Functions::npcsay(player, n, &arr!([s("blooming goblins, such dirty beasts")])).await;
                    Functions::say_3(player, n, &arr!([s("really!")])).await;
                    Functions::npcsay(player, n, &arr!([s("i've spent the whole morning cleaning up their do'ings")])).await;
                    Functions::say_3(player, n, &arr!([s("yuck")])).await;
                } else if selected == 1 {
                    Functions::npcsay(player, n, &arr!([s("next goblin i catch sneeking around's.."), s("..gonna be hung on my wall, little green..")])).await;
                    Functions::say_3(player, n, &arr!([s("yep..they can be troublesome")])).await;
                }
            }
        })
    }
    pub fn block_op_bound(&self, player: &Player, obj: &GameObject, click: Option<i32>) -> bool {
        return obj.get_id() == 181 || obj.get_id() == 182 || obj.get_id() == 183 || obj.get_id() == 184 || obj.get_id() == 185 || obj.get_id() == 186 || obj.get_id() == 194 || obj.get_id() == 197 && obj.get_x() == 278;
    }
    pub fn rail<'a>(&'a self, player: &'a Player, obj: &'a GameObject) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::mes(&arr!([s("you search the railing")]));
            Functions::delay_1(3).await;
            Functions::mes(&arr!([s("one railing is broken and needs to be replaced")]));
            Functions::delay_1(3).await;
            let rail_menu: i32 = Functions::multi(player, &arr!([s("try to replace railing"), s("leave it be")])).await;
            if rail_menu == 0 {
                if self.fail_to_replace() {
                    Functions::mes(&arr!([s("you attempt to replace the missing railing")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("but you fail and cut yourself trying")]));
                    Functions::delay_1(3).await;
                    player.damage(DataConversions::random(2, 3));
                } else {
                    Functions::mes(&arr!([s("you attempt to replace the missing railing")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("you replace the railing with no problems")]));
                    Functions::delay_1(3).await;
                    player.get_carried_items().remove(&Item::new(ItemId::RAILING_DWARF_CANNON.id()));
                    if obj.get_id() == 181 {
                        player.get_cache().store(&s("railone"), Some(true));
                    } else if obj.get_id() == 182 {
                        player.get_cache().store(&s("railtwo"), Some(true));
                    } else if obj.get_id() == 183 {
                        player.get_cache().store(&s("railthree"), Some(true));
                    } else if obj.get_id() == 184 {
                        player.get_cache().store(&s("railfour"), Some(true));
                    } else if obj.get_id() == 185 {
                        player.get_cache().store(&s("railfive"), Some(true));
                    } else if obj.get_id() == 186 {
                        player.get_cache().store(&s("railsix"), Some(true));
                    }
                }
            } else if rail_menu == 1 {
            }
        })
    }
    pub fn on_op_bound<'a>(&'a self, player: &'a Player, obj: &'a GameObject, click: Option<i32>) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == 193 {
                Functions::mes(&arr!([s("you search the railing")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("but find nothing of interest")]));
                Functions::delay_1(3).await;
            } else if obj.get_id() == 181 && player.get_quest_stage(self.get_quest_id()) == 1 {
                if player.get_cache().has_key(&s("railone")) {
                    player.message(&s("you have already fixed this railing"));
                    return;
                }
                self.rail(player, obj).await;
            } else if obj.get_id() == 182 && player.get_quest_stage(self.get_quest_id()) == 1 {
                if player.get_cache().has_key(&s("railtwo")) {
                    player.message(&s("you have already fixed this railing"));
                    return;
                }
                self.rail(player, obj).await;
            } else if obj.get_id() == 183 && player.get_quest_stage(self.get_quest_id()) == 1 {
                if player.get_cache().has_key(&s("railthree")) {
                    player.message(&s("you have already fixed this railing"));
                    return;
                }
                self.rail(player, obj).await;
            } else if obj.get_id() == 184 && player.get_quest_stage(self.get_quest_id()) == 1 {
                if player.get_cache().has_key(&s("railfour")) {
                    player.message(&s("you have already fixed this railing"));
                    return;
                }
                self.rail(player, obj).await;
            } else if obj.get_id() == 185 && player.get_quest_stage(self.get_quest_id()) == 1 {
                if player.get_cache().has_key(&s("railfive")) {
                    player.message(&s("you have already fixed this railing"));
                    return;
                }
                self.rail(player, obj).await;
            } else if obj.get_id() == 186 && player.get_quest_stage(self.get_quest_id()) == 1 {
                if player.get_cache().has_key(&s("railsix")) {
                    player.message(&s("you have already fixed this railing"));
                    return;
                }
                self.rail(player, obj).await;
            } else if obj.get_id() == 194 {
                if player.get_quest_stage(self.get_quest_id()) == 4 {
                    Functions::do_door(obj, player);
                } else {
                    player.message(&s("the door is locked"));
                }
            } else if obj.get_id() == 197 && obj.get_x() == 278 {
                if Functions::at_quest_stages(player, self.get_quest_id(), &arr!([5, 6, -1])) {
                    player.message(&s("you go through the door"));
                    Functions::do_door(obj, player);
                } else {
                    player.message(&s("the door is locked"));
                }
            }
        })
    }
    pub fn fail_to_replace(&self) -> bool {
        return DataConversions::random(0, 100) > 75;
    }
    pub fn fail_to_multi_cannon(&self) -> bool {
        return DataConversions::random(0, 100) > 60;
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        return obj.get_id() == 982 && obj.get_y() == 523 || (obj.get_id() == 981 || obj.get_id() == 985) || obj.get_id() == 994 || obj.get_id() == 983 || obj.get_id() == 986 || obj.get_id() == 987;
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == 981 {
                player.message(&s("you climb up the ladder"));
                if player.get_quest_stage_questinterface(&self.up()) == 0 {
                    player.message(&s("but the trap door will not open"));
                    return;
                }
                player.teleport_3(616, 1435, false);
            } else if obj.get_id() == 985 {
                player.message(&s("you climb down the ladder"));
                player.teleport_3(616, 493, false);
            } else if obj.get_id() == 982 && obj.get_y() == 523 {
                Functions::mes(&arr!([s("you cautiously enter the cave")]));
                Functions::delay_1(3).await;
                player.teleport_3(578, 3356, false);
            } else if obj.get_id() == 983 {
                Functions::mes(&arr!([s("you climb the mudpile")]));
                Functions::delay_1(3).await;
                player.teleport_3(578, 521, false);
            } else if obj.get_id() == 986 {
                Functions::mes(&arr!([s("you search the crate")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("but it's empty")]));
                Functions::delay_1(3).await;
            } else if obj.get_id() == 987 {
                if player.get_quest_stage_questinterface(&self.up()) == 3 && !player.get_cache().has_key(&s("savedlollk")) {
                    Functions::mes(&arr!([s("you search the crate")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("inside you see a dwarf child tied up")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("you untie the child")]));
                    Functions::delay_1(3).await;
                    let lollk: Npc = Functions::addnpc_world_int_int_int_int(&player.get_world(), NpcId::LOLLK.id(), 619, 3314, TimeUnit::SECONDS.to_millis(60) as i32);
                    Functions::npcsay(player, &lollk, &arr!([s("thank the heavens, you saved me"), s("i thought i'd be goblin lunch for sure")])).await;
                    Functions::say_3(player, &lollk, &arr!([s("are you ok?")])).await;
                    Functions::npcsay(player, &lollk, &arr!([s("i think so, i'd better run of home")])).await;
                    Functions::say_3(player, &lollk, &arr!([s("that's right , you get going, i'll catch up")])).await;
                    Functions::npcsay(player, &lollk, &arr!([s("thanks again brave adventurer")])).await;
                    Functions::mes(&arr!([s("the dwarf child runs off into the caverns")]));
                    Functions::delay_1(3).await;
                    player.get_cache().store(&s("savedlollk"), Some(true));
                    lollk.remove();
                } else {
                    Functions::mes(&arr!([s("you search the crate")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("but it's empty")]));
                    Functions::delay_1(3).await;
                }
            } else if obj.get_id() == 994 {
                if player.get_cache().has_key(&s("cannon_complete")) {
                    player.message(&s("It's a strange dwarf contraption"));
                    return;
                }
                player.message(&s("you inspect the multi cannon"));
                if player.get_cache().has_key(&s("pipe")) && player.get_cache().has_key(&s("barrel")) && player.get_cache().has_key(&s("axle")) && player.get_cache().has_key(&s("shaft")) {
                    player.message(&s("the cannon seems to be in complete working order"));
                    Functions::mes(&arr!([s("lawgof will be pleased")]));
                    Functions::delay_1(3).await;
                    player.get_cache().store(&s("cannon_complete"), Some(true));
                    player.get_cache().remove(&s("pipe"));
                    player.get_cache().remove(&s("barrel"));
                    player.get_cache().remove(&s("axle"));
                    player.get_cache().remove(&s("shaft"));
                    return;
                }
                if self.fail_to_multi_cannon() {
                    player.message(&s("you try, but can't quite find the problem"));
                    Functions::mes(&arr!([s("maybe you should inspect it again")]));
                    Functions::delay_1(3).await;
                } else {
                    player.message(&s("you see that there are some damaged components"));
                    Functions::mes(&arr!([s("a pipe, a gun barrel, an axle and a shaft seem to be damaged")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("which part of the cannon will you attempt to fix?")]));
                    Functions::delay_1(3).await;
                    let cannon_menu: i32 = Functions::multi_3(player, &null(), &arr!([s("Pipe"), s("Barrel"), s("Axle"), s("Shaft"), s("none")])).await;
                    if cannon_menu == 0 {
                        if player.get_cache().has_key(&s("pipe")) {
                            player.message(&s("you've already fixed this part of the cannon"));
                            return;
                        }
                        Functions::mes(&arr!([s("you use your tool kit and attempt to fix the pipe")]));
                        Functions::delay_1(3).await;
                        Functions::thinkbubble(&Item::new(ItemId::TOOL_KIT.id()));
                        if self.fail_to_multi_cannon() {
                            Functions::mes(&arr!([s("it's too hard, you fail to fix it")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("maybe you should try again")]));
                            Functions::delay_1(3).await;
                        } else {
                            Functions::mes(&arr!([s("after some tinkering you manage to fix it")]));
                            Functions::delay_1(3).await;
                            player.get_cache().store(&s("pipe"), Some(true));
                            player.inc_exp(Skill::CRAFTING().get().id().unwrap(), 5, true);
                        }
                    } else if cannon_menu == 1 {
                        if player.get_cache().has_key(&s("barrel")) {
                            player.message(&s("you've already fixed this part of the cannon"));
                            return;
                        }
                        Functions::mes(&arr!([s("you use your tool kit and attempt to fix the barrel")]));
                        Functions::delay_1(3).await;
                        Functions::thinkbubble(&Item::new(ItemId::TOOL_KIT.id()));
                        if self.fail_to_multi_cannon() {
                            Functions::mes(&arr!([s("it's too hard, you fail to fix it")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("maybe you should try again")]));
                            Functions::delay_1(3).await;
                        } else {
                            Functions::mes(&arr!([s("after some tinkering you manage to fix it")]));
                            Functions::delay_1(3).await;
                            player.get_cache().store(&s("barrel"), Some(true));
                            player.inc_exp(Skill::CRAFTING().get().id().unwrap(), 5, true);
                        }
                    } else if cannon_menu == 2 {
                        if player.get_cache().has_key(&s("axle")) {
                            player.message(&s("you've already fixed this part of the cannon"));
                            return;
                        }
                        Functions::mes(&arr!([s("you use your tool kit and attempt to fix the axle")]));
                        Functions::delay_1(3).await;
                        Functions::thinkbubble(&Item::new(ItemId::TOOL_KIT.id()));
                        if self.fail_to_multi_cannon() {
                            Functions::mes(&arr!([s("it's too hard, you fail to fix it")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("maybe you should try again")]));
                            Functions::delay_1(3).await;
                        } else {
                            Functions::mes(&arr!([s("after some tinkering you manage to fix it")]));
                            Functions::delay_1(3).await;
                            player.get_cache().store(&s("axle"), Some(true));
                            player.inc_exp(Skill::CRAFTING().get().id().unwrap(), 5, true);
                        }
                    } else if cannon_menu == 3 {
                        if player.get_cache().has_key(&s("shaft")) {
                            player.message(&s("you've already fixed this part of the cannon"));
                            return;
                        }
                        Functions::mes(&arr!([s("you use your tool kit and attempt to fix the shaft")]));
                        Functions::delay_1(3).await;
                        Functions::thinkbubble(&Item::new(ItemId::TOOL_KIT.id()));
                        if self.fail_to_multi_cannon() {
                            Functions::mes(&arr!([s("it's too hard, you fail to fix it")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("maybe you should try again")]));
                            Functions::delay_1(3).await;
                        } else {
                            Functions::mes(&arr!([s("after some tinkering you manage to fix it")]));
                            Functions::delay_1(3).await;
                            player.get_cache().store(&s("shaft"), Some(true));
                            player.inc_exp(Skill::CRAFTING().get().id().unwrap(), 5, true);
                        }
                    } else if cannon_menu == 4 {
                    }
                }
            }
        })
    }
    pub fn block_take_obj(&self, player: &Player, i: &GroundItem) -> bool {
        return i.get_id() == ItemId::DWARF_REMAINS.id();
    }
    pub fn on_take_obj<'a>(&'a self, player: &'a Player, i: &'a GroundItem) -> Later<'a, ()> {
        Box::pin(async move {
            if i.get_id() == ItemId::DWARF_REMAINS.id() {
                if player.get_carried_items().has_catalog_id_2(ItemId::DWARF_REMAINS.id(), &Optional::of(&Some(false))) {
                    player.message(&s("carrying one 'dwarfs remains' is bad enough"));
                    return;
                }
                if player.get_quest_stage_questinterface(&self.up()) == 2 && !player.get_cache().has_key(&s("grabed_dwarf_remains")) {
                    player.get_cache().store(&s("grabed_dwarf_remains"), Some(true));
                }
                player.get_world().unregister_item(i);
                Functions::give(player, ItemId::DWARF_REMAINS.id(), 1);
            }
        })
    }
}
