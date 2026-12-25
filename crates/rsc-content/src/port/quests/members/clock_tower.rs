// Translated from com.openrsc.server.plugins.authentic.quests.members.ClockTower by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub ClockTower(ClockTowerFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.ClockTower" [QuestInterface, TalkNpcTrigger, OpLocTrigger, UseLocTrigger, OpBoundTrigger, UseObjTrigger, TakeObjTrigger] {
    }
    methods {
        QUEST_INTERFACE_GET_QUEST_ID: fn(&Obj) -> i32 = |this| ClockTower::of(this).get_quest_id();
        QUEST_INTERFACE_GET_QUEST_NAME: fn(&Obj) -> Str = |this| ClockTower::of(this).get_quest_name();
        QUEST_INTERFACE_GET_QUEST_POINTS: fn(&Obj) -> i32 = |this| ClockTower::of(this).get_quest_points();
        QUEST_INTERFACE_IS_MEMBERS: fn(&Obj) -> bool = |this| ClockTower::of(this).is_members();
        QUEST_INTERFACE_HANDLE_REWARD: for<'b> fn(&'b Obj, &'b Player) -> Later<'b, ()> = |this, player| ClockTower::of(this).handle_reward(player);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| ClockTower::of(this).block_talk_npc(player, n);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| ClockTower::of(this).on_talk_npc(player, n);
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| ClockTower::of(this).block_op_loc(player, obj, command);
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, command| ClockTower::of(this).on_op_loc(player, obj, command);
        USE_LOC_TRIGGER_BLOCK_USE_LOC: fn(&Obj, &Player, &GameObject, &Item) -> bool = |this, player, obj, item| ClockTower::of(this).block_use_loc(player, obj, item);
        USE_LOC_TRIGGER_ON_USE_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Item) -> Later<'b, ()> = |this, player, obj, item| ClockTower::of(this).on_use_loc(player, obj, item);
        OP_BOUND_TRIGGER_BLOCK_OP_BOUND: fn(&Obj, &Player, &GameObject, Option<i32>) -> bool = |this, player, obj, click| ClockTower::of(this).block_op_bound(player, obj, click);
        OP_BOUND_TRIGGER_ON_OP_BOUND: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, Option<i32>) -> Later<'b, ()> = |this, player, obj, click| ClockTower::of(this).on_op_bound(player, obj, click);
        USE_OBJ_TRIGGER_BLOCK_USE_OBJ: fn(&Obj, &Player, &GroundItem, &Item) -> bool = |this, player, item, my_item| ClockTower::of(this).block_use_obj(player, item, my_item);
        USE_OBJ_TRIGGER_ON_USE_OBJ: for<'b> fn(&'b Obj, &'b Player, &'b GroundItem, &'b Item) -> Later<'b, ()> = |this, player, item, my_item| ClockTower::of(this).on_use_obj(player, item, my_item);
        TAKE_OBJ_TRIGGER_BLOCK_TAKE_OBJ: fn(&Obj, &Player, &GroundItem) -> bool = |this, player, i| ClockTower::of(this).block_take_obj(player, i);
        TAKE_OBJ_TRIGGER_ON_TAKE_OBJ: for<'b> fn(&'b Obj, &'b Player, &'b GroundItem) -> Later<'b, ()> = |this, player, i| ClockTower::of(this).on_take_obj(player, i);
    }
}

impl ClockTower {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn get_quest_id(&self) -> i32 {
        return ServerConstantsQuests::CLOCK_TOWER;
    }
    pub fn get_quest_name(&self) -> Str {
        return s("Clock tower (members)");
    }
    pub fn get_quest_points(&self) -> i32 {
        return Quest::CLOCK_TOWER().get().reward().get_quest_points();
    }
    pub fn is_members(&self) -> bool {
        return true;
    }
    pub fn handle_reward<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            let reward: QuestReward = Quest::CLOCK_TOWER().get().reward();
            for xp_reward in reward.get_xp_rewards().each() {
                Functions::inc_stat(player, xp_reward.get_skill().id(), Some(xp_reward.get_base_xp()), Some(xp_reward.get_var_xp()));
            }
            Functions::inc_qp(player, Some(reward.get_quest_points()), true);
            player.get_cache().remove(&s("rats_dead"));
            player.get_cache().remove(&s("1st_cog"));
            player.get_cache().remove(&s("2nd_cog"));
            player.get_cache().remove(&s("3rd_cog"));
            player.get_cache().remove(&s("4th_cog"));
            Functions::give(player, ItemId::COINS.id(), 500);
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::BROTHER_KOJO.id();
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::BROTHER_KOJO.id() {
                match player.get_quest_stage_questinterface(&self.up()) {
                    0 => {
                        Functions::say_3(player, n, &arr!([s("Hello Monk")])).await;
                        Functions::npcsay(player, n, &arr!([s("Hello traveller, I'm Brother Kojo"), s("Do you know the time?")])).await;
                        Functions::say_3(player, n, &arr!([s("No... Sorry")])).await;
                        Functions::npcsay(player, n, &arr!([s("Oh dear, oh dear, I must fix the clock"), s("The town people are becoming angry"), s("Please could you help?")])).await;
                        let menu: i32 = Functions::multi_3(player, n, &arr!([s("Ok old monk what can I do?"), s("Not now old monk")])).await;
                        if menu == 0 {
                            Functions::npcsay(player, n, &arr!([player.get_text(&s("ClockTowerKojoOhThankYou")), s("In the cellar below you'll find four cogs"), s("They're too heavy for me, but you should"), s("Be able to carry them one at a time"), s("One goes on each floor"), s("But I can't remember which goes where")])).await;
                            Functions::say_3(player, n, &arr!([s("I'll do my best")])).await;
                            Functions::npcsay(player, n, &arr!([s("Be careful, strange beasts dwell in the cellars")])).await;
                            Functions::set_quest_stage(player, &self.up(), 1);
                        } else if menu == 1 {
                            Functions::npcsay(player, n, &arr!([s("Ok then")])).await;
                        }
                    }
                    1 => {
                        if player.get_cache().has_key(&s("1st_cog")) && player.get_cache().has_key(&s("2nd_cog")) && player.get_cache().has_key(&s("3rd_cog")) && player.get_cache().has_key(&s("4th_cog")) {
                            Functions::say_3(player, n, &arr!([s("I have replaced all the cogs")])).await;
                            Functions::npcsay(player, n, &arr!([s("Really..? wait, listen")])).await;
                            player.message(&s("Tick Tock, Tick Tock"));
                            Functions::npcsay(player, n, &arr!([s("Well done, well done")])).await;
                            player.message(&s("Tick Tock, Tick Tock"));
                            Functions::npcsay(player, n, &arr!([s("Yes yes yes, you've done it"), s("You are clever")])).await;
                            player.message(&s("You have completed the clock tower quest"));
                            Functions::npcsay(player, n, &arr!([s("That will please the village folk"), s("Please take these coins as a reward")])).await;
                            player.send_quest_complete(ServerConstantsQuests::CLOCK_TOWER).await;
                            return;
                        }
                        Functions::say_3(player, n, &arr!([s("Hello again")])).await;
                        Functions::npcsay(player, n, &arr!([s("Oh hello, are you having trouble?"), s("The cogs are in four rooms below us"), s("Place one cog on a pole on each"), s("Of the four tower levels")])).await;
                    }
                    -1 => {
                        Functions::say_3(player, n, &arr!([s("Hello again Brother Kojo")])).await;
                        Functions::npcsay(player, n, &arr!([s("Oh hello there traveller"), s("You've done a grand job with the clock"), s("It's just like new")])).await;
                    }
                    _ => {}
                }
            }
        })
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        return obj.get_id() == 362 || obj.get_id() == 363 || obj.get_id() == 364 || obj.get_id() == 365 || (obj.get_id() == 373 || obj.get_id() == 374) || obj.get_id() == 371 && obj.get_y() == 3475;
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == 362 || obj.get_id() == 363 || obj.get_id() == 364 || obj.get_id() == 365 {
                match player.get_quest_stage_questinterface(&self.up()) {
                    0 | 1 => {
                        if player.get_cache().has_key(&s("1st_cog")) && obj.get_id() == 364 && obj.get_x() == 581 && obj.get_y() == 2525 {
                            player.message(&s("There's a large cog on this pole"));
                            return;
                        } else if player.get_cache().has_key(&s("2nd_cog")) && obj.get_id() == 365 && obj.get_x() == 581 && obj.get_y() == 639 {
                            player.message(&s("There's a large cog on this pole"));
                            return;
                        } else if player.get_cache().has_key(&s("3rd_cog")) && obj.get_id() == 362 && obj.get_x() == 580 && obj.get_y() == 3470 {
                            player.message(&s("There's a large cog on this pole"));
                            return;
                        } else if player.get_cache().has_key(&s("4th_cog")) && obj.get_id() == 363 && obj.get_x() == 582 && obj.get_y() == 1582 {
                            player.message(&s("There's a large cog on this pole"));
                            return;
                        }
                        player.message(&s("A large pole, a cog is missing"));
                    }
                    -1 => {
                        player.message(&s("The clock is now working"));
                    }
                    _ => {}
                }
            } else if obj.get_id() == 373 || obj.get_id() == 374 {
                let mut dyn_gate: GameObject = null();
                let mut stat_gate: GameObject = null();
                let mut new_gate: GameObject = null();
                let mut correct_setup: bool = false;
                if obj.get_id() == 373 {
                    dyn_gate = player.get_world().get_region_manager().get_region(&Point::location(594, 3475)).get_game_object_2(&Point::location(594, 3475), player);
                    stat_gate = player.get_world().get_region_manager().get_region(&Point::location(590, 3475)).get_game_object_2(&Point::location(590, 3475), player);
                    correct_setup = dyn_gate.get_id() == 372 && stat_gate.get_id() == 372;
                } else {
                    dyn_gate = player.get_world().get_region_manager().get_region(&Point::location(590, 3475)).get_game_object_2(&Point::location(590, 3475), player);
                    stat_gate = player.get_world().get_region_manager().get_region(&Point::location(594, 3475)).get_game_object_2(&Point::location(594, 3475), player);
                    correct_setup = dyn_gate.get_id() == 371 && stat_gate.get_id() == 371;
                }
                if dyn_gate.get_id() == 371 {
                    player.message(&s("The gate swings open"));
                    new_gate = GameObject::new_5(&player.get_world(), &dyn_gate.get_location(), 372, 0, 0);
                    player.get_world().register_game_object(&new_gate);
                } else {
                    player.message(&s("The gate creaks shut"));
                    new_gate = GameObject::new_5(&player.get_world(), &dyn_gate.get_location(), 371, 0, 0);
                    player.get_world().register_game_object(&new_gate);
                }
                if player.get_cache().has_key(&s("foodtrough")) && correct_setup {
                    Functions::mes(&arr!([s("In their panic the rats bend and twist")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("The cage bars with their teeth")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("They're becoming weak, some have collapsed")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("The rats are eating the poison")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("They're becoming weak, some have collapsed")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("The rats are slowly dying")]));
                    Functions::delay_1(3).await;
                    for rats in player.get_view_area().get_npcs_in_view().each() {
                        if rats.get_id() == NpcId::DUNGEON_RAT.id() {
                            rats.remove();
                        }
                    }
                    player.get_cache().remove(&s("foodtrough"));
                    player.get_cache().store(&s("rats_dead"), Some(true));
                }
            } else if obj.get_id() == 371 && obj.get_y() == 3475 {
                player.message(&s("The gate is locked"));
                if player.get_x() == obj.get_x() - 1 {
                    Functions::delay_1(2).await;
                    player.message(&s("but it looks like you might be able to climb over"));
                    player.message(&s("Would you like to give it a shot?"));
                    let climb_gate: i32 = Functions::multi(player, &arr!([s("Yes, climb the gate"), s("No, I'll stay here for now")])).await;
                    if climb_gate == -1 {
                        return;
                    }
                    if climb_gate == 0 {
                        player.message(&s("you place your feet on the horizontal bars of the gate and try to lift yourself up"));
                        Functions::delay_1(3).await;
                        if Formulae::cut_web() {
                            player.message(&s("You hop the gate"));
                            player.set_location(&Point::new(obj.get_x(), player.get_y()));
                        } else {
                            if player.get_skills().get_level(Skill::HITS().get().id().unwrap()) > 5 {
                                player.message(&s("You cut yourself on the pointy bars of the gate..."));
                                player.damage(1);
                            } else {
                                player.message(&s("you scrape against the top of the ceiling"));
                            }
                            player.set_location(&Point::new(obj.get_x(), player.get_y()));
                            player.message(&s("but manage to make it over"));
                        }
                    } else {
                        player.message(&s("You decide to wait instead."));
                    }
                } else {
                    player.message(&s("The gate will not open from here"));
                }
            }
        })
    }
    pub fn block_use_loc(&self, player: &Player, obj: &GameObject, item: &Item) -> bool {
        return obj.get_id() == 375 && item.get_catalog_id() == ItemId::RAT_POISON.id() || (obj.get_id() == 364 || obj.get_id() == 363 || obj.get_id() == 362 || obj.get_id() == 365) && (item.get_catalog_id() == ItemId::LARGE_COG_PURPLE.id() || item.get_catalog_id() == ItemId::LARGE_COG_BLACK.id() || item.get_catalog_id() == ItemId::LARGE_COG_BLUE.id() || item.get_catalog_id() == ItemId::LARGE_COG_RED.id());
    }
    pub fn on_use_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == 375 && item.get_catalog_id() == ItemId::RAT_POISON.id() {
                player.message(&s("You pour the rat poison into the feeding trough"));
                player.get_carried_items().remove(&Item::new(ItemId::RAT_POISON.id()));
                player.get_cache().store(&s("foodtrough"), Some(true));
            } else if (obj.get_id() == 364 || obj.get_id() == 363 || obj.get_id() == 362 || obj.get_id() == 365) && item.get_catalog_id() == ItemId::LARGE_COG_PURPLE.id() {
                if obj.get_id() == 364 && obj.get_x() == 581 && obj.get_y() == 2525 {
                    if Functions::at_quest_stage_player_questinterface_int(player, &self.up(), 1) && !player.get_cache().has_key(&s("1st_cog")) {
                        player.message(&s("The cog fits perfectly"));
                        player.get_carried_items().remove(&Item::new(ItemId::LARGE_COG_PURPLE.id()));
                        player.get_cache().store(&s("1st_cog"), Some(true));
                    } else if Functions::at_quest_stage_player_questinterface_int(player, &self.up(), -1) || player.get_cache().has_key(&s("1st_cog")) {
                        player.message(&s("You have already placed a cog here"));
                    }
                } else {
                    player.message(&s("The cog doesn't fit"));
                }
            } else if (obj.get_id() == 364 || obj.get_id() == 363 || obj.get_id() == 362 || obj.get_id() == 365) && item.get_catalog_id() == ItemId::LARGE_COG_BLACK.id() {
                if obj.get_id() == 365 && obj.get_x() == 581 && obj.get_y() == 639 {
                    if Functions::at_quest_stage_player_questinterface_int(player, &self.up(), 1) && !player.get_cache().has_key(&s("2nd_cog")) {
                        player.message(&s("The cog fits perfectly"));
                        player.get_carried_items().remove(&Item::new(ItemId::LARGE_COG_BLACK.id()));
                        player.get_cache().store(&s("2nd_cog"), Some(true));
                    } else if Functions::at_quest_stage_player_questinterface_int(player, &self.up(), -1) || player.get_cache().has_key(&s("2nd_cog")) {
                        player.message(&s("You have already placed a cog here"));
                    }
                } else {
                    player.message(&s("The cog doesn't fit"));
                }
            } else if (obj.get_id() == 364 || obj.get_id() == 363 || obj.get_id() == 362 || obj.get_id() == 365) && item.get_catalog_id() == ItemId::LARGE_COG_BLUE.id() {
                if obj.get_id() == 362 && obj.get_x() == 580 && obj.get_y() == 3470 {
                    if Functions::at_quest_stage_player_questinterface_int(player, &self.up(), 1) && !player.get_cache().has_key(&s("3rd_cog")) {
                        player.message(&s("The cog fits perfectly"));
                        player.get_carried_items().remove(&Item::new(ItemId::LARGE_COG_BLUE.id()));
                        player.get_cache().store(&s("3rd_cog"), Some(true));
                    } else if Functions::at_quest_stage_player_questinterface_int(player, &self.up(), -1) || player.get_cache().has_key(&s("3rd_cog")) {
                        player.message(&s("You have already placed a cog here"));
                    }
                } else {
                    player.message(&s("The cog doesn't fit"));
                }
            } else if (obj.get_id() == 364 || obj.get_id() == 363 || obj.get_id() == 362 || obj.get_id() == 365) && item.get_catalog_id() == ItemId::LARGE_COG_RED.id() {
                if obj.get_id() == 363 && obj.get_x() == 582 && obj.get_y() == 1582 {
                    if Functions::at_quest_stage_player_questinterface_int(player, &self.up(), 1) && !player.get_cache().has_key(&s("4th_cog")) {
                        player.message(&s("The cog fits perfectly"));
                        player.get_carried_items().remove(&Item::new(ItemId::LARGE_COG_RED.id()));
                        player.get_cache().store(&s("4th_cog"), Some(true));
                    } else if Functions::at_quest_stage_player_questinterface_int(player, &self.up(), -1) || player.get_cache().has_key(&s("4th_cog")) {
                        player.message(&s("You have already placed a cog here"));
                    }
                } else {
                    player.message(&s("The cog doesn't fit"));
                }
            }
        })
    }
    pub fn block_op_bound(&self, player: &Player, obj: &GameObject, click: Option<i32>) -> bool {
        return obj.get_id() == 111 || obj.get_id() == 22 && obj.get_x() == 584 && obj.get_y() == 3457;
    }
    pub fn on_op_bound<'a>(&'a self, player: &'a Player, obj: &'a GameObject, click: Option<i32>) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == 111 {
                if player.get_cache().has_key(&s("rats_dead")) || Functions::at_quest_stage_player_questinterface_int(player, &self.up(), -1) {
                    player.message(&s("In a panic to escape, the rats have.."));
                    Functions::delay().await;
                    player.message(&s("..bent the bars, you can just crawl through"));
                    if player.get_x() >= 583 {
                        player.set_location_2(&Point::location(582, 3476), true);
                    } else {
                        player.set_location_2(&Point::location(583, 3476), true);
                    }
                }
            } else if obj.get_id() == 22 && obj.get_x() == 584 && obj.get_y() == 3457 {
                player.play_sound(&s("secretdoor"));
                player.message(&s("You just went through a secret door"));
                Functions::do_door_3(obj, player, 16);
            }
        })
    }
    pub fn block_use_obj(&self, player: &Player, item: &GroundItem, my_item: &Item) -> bool {
        return my_item.get_catalog_id() == ItemId::BUCKET_OF_WATER.id() && item.get_id() == ItemId::LARGE_COG_BLACK.id();
    }
    pub fn on_use_obj<'a>(&'a self, player: &'a Player, item: &'a GroundItem, my_item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if my_item.get_catalog_id() == ItemId::BUCKET_OF_WATER.id() && item.get_id() == ItemId::LARGE_COG_BLACK.id() {
                Functions::mes(&arr!([s("You pour water over the cog")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("The cog quickly cools down")]));
                Functions::delay_1(3).await;
                if player.get_carried_items().has_catalog_id_2(ItemId::LARGE_COG_BLACK.id(), &Optional::<Option<bool>>::empty()) || player.get_carried_items().has_catalog_id_2(ItemId::LARGE_COG_PURPLE.id(), &Optional::<Option<bool>>::empty()) || player.get_carried_items().has_catalog_id_2(ItemId::LARGE_COG_BLUE.id(), &Optional::<Option<bool>>::empty()) || player.get_carried_items().has_catalog_id_2(ItemId::LARGE_COG_RED.id(), &Optional::<Option<bool>>::empty()) {
                    player.message(&s("You can only carry one"));
                } else {
                    player.message(&s("You take the cog"));
                    Functions::give(player, ItemId::LARGE_COG_BLACK.id(), 1);
                    player.get_carried_items().remove(&Item::new(ItemId::BUCKET_OF_WATER.id()));
                }
            }
        })
    }
    pub fn block_take_obj(&self, player: &Player, i: &GroundItem) -> bool {
        if i.get_id() == ItemId::LARGE_COG_PURPLE.id() || i.get_id() == ItemId::LARGE_COG_BLUE.id() || i.get_id() == ItemId::LARGE_COG_RED.id() {
            if player.get_carried_items().has_catalog_id_2(ItemId::LARGE_COG_PURPLE.id(), &Optional::<Option<bool>>::empty()) || player.get_carried_items().has_catalog_id_2(ItemId::LARGE_COG_BLACK.id(), &Optional::<Option<bool>>::empty()) || player.get_carried_items().has_catalog_id_2(ItemId::LARGE_COG_BLUE.id(), &Optional::<Option<bool>>::empty()) || player.get_carried_items().has_catalog_id_2(ItemId::LARGE_COG_RED.id(), &Optional::<Option<bool>>::empty()) {
                player.message(&s("The cogs are heavy, you can only carry one"));
                return true;
            }
            return false;
        } else if i.get_id() == ItemId::LARGE_COG_BLACK.id() {
            return true;
        }
        return false;
    }
    pub fn on_take_obj<'a>(&'a self, player: &'a Player, i: &'a GroundItem) -> Later<'a, ()> {
        Box::pin(async move {
            if i.get_id() == ItemId::LARGE_COG_BLACK.id() {
                if player.get_carried_items().has_catalog_id(ItemId::ICE_GLOVES.id()) && player.get_carried_items().get_equipment().has_equipped(ItemId::ICE_GLOVES.id()) {
                    Functions::mes(&arr!([s("The ice gloves cool down the cog")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("You can carry it now")]));
                    Functions::delay_1(3).await;
                    if player.get_carried_items().has_catalog_id_2(ItemId::LARGE_COG_BLACK.id(), &Optional::<Option<bool>>::empty()) || player.get_carried_items().has_catalog_id_2(ItemId::LARGE_COG_PURPLE.id(), &Optional::<Option<bool>>::empty()) || player.get_carried_items().has_catalog_id_2(ItemId::LARGE_COG_BLUE.id(), &Optional::<Option<bool>>::empty()) || player.get_carried_items().has_catalog_id_2(ItemId::LARGE_COG_RED.id(), &Optional::<Option<bool>>::empty()) {
                        player.message(&s("You can only carry one"));
                    } else {
                        player.message(&s("You take the cog"));
                        Functions::give(player, ItemId::LARGE_COG_BLACK.id(), 1);
                    }
                } else if player.get_carried_items().has_catalog_id_2(ItemId::BUCKET_OF_WATER.id(), &Optional::of(&Some(false))) {
                    Functions::mes(&arr!([s("You pour water over the cog")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("The cog quickly cools down")]));
                    Functions::delay_1(3).await;
                    if player.get_carried_items().has_catalog_id_2(ItemId::LARGE_COG_BLACK.id(), &Optional::<Option<bool>>::empty()) || player.get_carried_items().has_catalog_id_2(ItemId::LARGE_COG_PURPLE.id(), &Optional::<Option<bool>>::empty()) || player.get_carried_items().has_catalog_id_2(ItemId::LARGE_COG_BLUE.id(), &Optional::<Option<bool>>::empty()) || player.get_carried_items().has_catalog_id_2(ItemId::LARGE_COG_RED.id(), &Optional::<Option<bool>>::empty()) {
                        player.message(&s("You can only carry one"));
                    } else {
                        player.message(&s("You take the cog"));
                        Functions::give(player, ItemId::LARGE_COG_BLACK.id(), 1);
                        player.get_carried_items().remove(&Item::new(ItemId::BUCKET_OF_WATER.id()));
                    }
                } else {
                    Functions::mes(&arr!([s("The cog is red hot from the flames, too hot to carry")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("The cogs are heavy")]));
                    Functions::delay_1(3).await;
                    if player.get_carried_items().has_catalog_id_2(ItemId::LARGE_COG_BLACK.id(), &Optional::<Option<bool>>::empty()) || player.get_carried_items().has_catalog_id_2(ItemId::LARGE_COG_PURPLE.id(), &Optional::<Option<bool>>::empty()) || player.get_carried_items().has_catalog_id_2(ItemId::LARGE_COG_BLUE.id(), &Optional::<Option<bool>>::empty()) || player.get_carried_items().has_catalog_id_2(ItemId::LARGE_COG_RED.id(), &Optional::<Option<bool>>::empty()) {
                        player.message(&s("You can only carry one"));
                    }
                }
            }
        })
    }
}
