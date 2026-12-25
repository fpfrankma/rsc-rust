// Translated from com.openrsc.server.plugins.authentic.quests.members.WitchesHouse by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub WitchesHouse(WitchesHouseFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.WitchesHouse" [QuestInterface, TalkNpcTrigger, OpBoundTrigger, OpLocTrigger, DropObjTrigger, UseNpcTrigger, KillNpcTrigger, TakeObjTrigger, AttackNpcTrigger] {
    }
    methods {
        QUEST_INTERFACE_GET_QUEST_ID: fn(&Obj) -> i32 = |this| WitchesHouse::of(this).get_quest_id();
        QUEST_INTERFACE_GET_QUEST_NAME: fn(&Obj) -> Str = |this| WitchesHouse::of(this).get_quest_name();
        QUEST_INTERFACE_GET_QUEST_POINTS: fn(&Obj) -> i32 = |this| WitchesHouse::of(this).get_quest_points();
        QUEST_INTERFACE_IS_MEMBERS: fn(&Obj) -> bool = |this| WitchesHouse::of(this).is_members();
        QUEST_INTERFACE_HANDLE_REWARD: for<'b> fn(&'b Obj, &'b Player) -> Later<'b, ()> = |this, player| WitchesHouse::of(this).handle_reward(player);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| WitchesHouse::of(this).block_talk_npc(player, n);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| WitchesHouse::of(this).on_talk_npc(player, n);
        OP_BOUND_TRIGGER_BLOCK_OP_BOUND: fn(&Obj, &Player, &GameObject, Option<i32>) -> bool = |this, player, obj, click| WitchesHouse::of(this).block_op_bound(player, obj, click);
        OP_BOUND_TRIGGER_ON_OP_BOUND: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, Option<i32>) -> Later<'b, ()> = |this, player, obj, click| WitchesHouse::of(this).on_op_bound(player, obj, click);
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| WitchesHouse::of(this).block_op_loc(player, obj, command);
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, command| WitchesHouse::of(this).on_op_loc(player, obj, command);
        DROP_OBJ_TRIGGER_BLOCK_DROP_OBJ: fn(&Obj, &Player, Option<i32>, &Item, Option<bool>) -> bool = |this, player, inv_index, item, from_inventory| WitchesHouse::of(this).block_drop_obj(player, inv_index, item, from_inventory);
        DROP_OBJ_TRIGGER_ON_DROP_OBJ: for<'b> fn(&'b Obj, &'b Player, Option<i32>, &'b Item, Option<bool>) -> Later<'b, ()> = |this, player, inv_index, item, from_inventory| WitchesHouse::of(this).on_drop_obj(player, inv_index, item, from_inventory);
        USE_NPC_TRIGGER_BLOCK_USE_NPC: fn(&Obj, &Player, &Npc, &Item) -> bool = |this, player, npc, item| WitchesHouse::of(this).block_use_npc(player, npc, item);
        USE_NPC_TRIGGER_ON_USE_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc, &'b Item) -> Later<'b, ()> = |this, player, npc, item| WitchesHouse::of(this).on_use_npc(player, npc, item);
        KILL_NPC_TRIGGER_BLOCK_KILL_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, npc| WitchesHouse::of(this).block_kill_npc(player, npc);
        KILL_NPC_TRIGGER_ON_KILL_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, npc| WitchesHouse::of(this).on_kill_npc(player, npc);
        ATTACK_NPC_TRIGGER_ON_ATTACK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, affectedmob| WitchesHouse::of(this).on_attack_npc(player, affectedmob);
        ATTACK_NPC_TRIGGER_BLOCK_ATTACK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| WitchesHouse::of(this).block_attack_npc(player, n);
        TAKE_OBJ_TRIGGER_BLOCK_TAKE_OBJ: fn(&Obj, &Player, &GroundItem) -> bool = |this, player, i| WitchesHouse::of(this).block_take_obj(player, i);
        TAKE_OBJ_TRIGGER_ON_TAKE_OBJ: for<'b> fn(&'b Obj, &'b Player, &'b GroundItem) -> Later<'b, ()> = |this, player, i| WitchesHouse::of(this).on_take_obj(player, i);
    }
}

impl WitchesHouse {
    pub const WITCHES_HOUSE_CUPBOARD_OPEN: i32 = 259;
    pub const WITCHES_HOUSE_CUPBOARD_CLOSED: i32 = 258;
    #[allow(non_snake_case)]
    pub fn METAL_ARMOURS() -> &'static Field<Array<i32>> {
        static_field!(Array<i32> = arr!([ItemId::BRONZE_PLATE_MAIL_BODY.id(), ItemId::IRON_PLATE_MAIL_BODY.id(), ItemId::STEEL_PLATE_MAIL_BODY.id(), ItemId::MITHRIL_PLATE_MAIL_BODY.id(), ItemId::ADAMANTITE_PLATE_MAIL_BODY.id(), ItemId::BLACK_PLATE_MAIL_BODY.id(), ItemId::RUNE_PLATE_MAIL_BODY.id(), ItemId::BRONZE_PLATE_MAIL_TOP.id(), ItemId::IRON_PLATE_MAIL_TOP.id(), ItemId::STEEL_PLATE_MAIL_TOP.id(), ItemId::MITHRIL_PLATE_MAIL_TOP.id(), ItemId::ADAMANTITE_PLATE_MAIL_TOP.id(), ItemId::BLACK_PLATE_MAIL_TOP.id(), ItemId::RUNE_PLATE_MAIL_TOP.id(), ItemId::BRONZE_CHAIN_MAIL_BODY.id(), ItemId::IRON_CHAIN_MAIL_BODY.id(), ItemId::STEEL_CHAIN_MAIL_BODY.id(), ItemId::MITHRIL_CHAIN_MAIL_BODY.id(), ItemId::ADAMANTITE_CHAIN_MAIL_BODY.id(), ItemId::BLACK_CHAIN_MAIL_BODY.id(), ItemId::RUNE_CHAIN_MAIL_BODY.id(), ItemId::DRAGON_SCALE_MAIL.id(), ItemId::BRONZE_CHAIN_MAIL_LEGS.id(), ItemId::IRON_CHAIN_MAIL_LEGS.id(), ItemId::STEEL_CHAIN_MAIL_LEGS.id(), ItemId::MITHRIL_CHAIN_MAIL_LEGS.id(), ItemId::ADAMANTITE_CHAIN_MAIL_LEGS.id(), ItemId::BLACK_CHAIN_MAIL_LEGS.id(), ItemId::RUNE_CHAIN_MAIL_LEGS.id(), ItemId::BRONZE_PLATE_MAIL_LEGS.id(), ItemId::IRON_PLATE_MAIL_LEGS.id(), ItemId::STEEL_PLATE_MAIL_LEGS.id(), ItemId::MITHRIL_PLATE_MAIL_LEGS.id(), ItemId::ADAMANTITE_PLATE_MAIL_LEGS.id(), ItemId::BLACK_PLATE_MAIL_LEGS.id(), ItemId::RUNE_PLATE_MAIL_LEGS.id(), ItemId::BRONZE_PLATED_SKIRT.id(), ItemId::IRON_PLATED_SKIRT.id(), ItemId::STEEL_PLATED_SKIRT.id(), ItemId::MITHRIL_PLATED_SKIRT.id(), ItemId::ADAMANTITE_PLATED_SKIRT.id(), ItemId::BLACK_PLATED_SKIRT.id(), ItemId::RUNE_SKIRT.id(), ItemId::MEDIUM_BRONZE_HELMET.id(), ItemId::MEDIUM_IRON_HELMET.id(), ItemId::MEDIUM_STEEL_HELMET.id(), ItemId::MEDIUM_MITHRIL_HELMET.id(), ItemId::MEDIUM_ADAMANTITE_HELMET.id(), ItemId::MEDIUM_BLACK_HELMET.id(), ItemId::MEDIUM_RUNE_HELMET.id(), ItemId::DRAGON_MEDIUM_HELMET.id(), ItemId::LARGE_BRONZE_HELMET.id(), ItemId::LARGE_IRON_HELMET.id(), ItemId::LARGE_STEEL_HELMET.id(), ItemId::LARGE_MITHRIL_HELMET.id(), ItemId::LARGE_ADAMANTITE_HELMET.id(), ItemId::LARGE_BLACK_HELMET.id(), ItemId::LARGE_RUNE_HELMET.id(), ItemId::BRONZE_SQUARE_SHIELD.id(), ItemId::IRON_SQUARE_SHIELD.id(), ItemId::STEEL_SQUARE_SHIELD.id(), ItemId::MITHRIL_SQUARE_SHIELD.id(), ItemId::ADAMANTITE_SQUARE_SHIELD.id(), ItemId::BLACK_SQUARE_SHIELD.id(), ItemId::RUNE_SQUARE_SHIELD.id(), ItemId::DRAGON_SQUARE_SHIELD.id(), ItemId::BRONZE_KITE_SHIELD.id(), ItemId::IRON_KITE_SHIELD.id(), ItemId::STEEL_KITE_SHIELD.id(), ItemId::MITHRIL_KITE_SHIELD.id(), ItemId::ADAMANTITE_KITE_SHIELD.id(), ItemId::BLACK_KITE_SHIELD.id(), ItemId::RUNE_KITE_SHIELD.id()]))
    }
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn get_quest_id(&self) -> i32 {
        return ServerConstantsQuests::WITCHS_HOUSE;
    }
    pub fn get_quest_name(&self) -> Str {
        return s("Witch's house (members)");
    }
    pub fn get_quest_points(&self) -> i32 {
        return Quest::WITCHS_HOUSE().get().reward().get_quest_points();
    }
    pub fn is_members(&self) -> bool {
        return true;
    }
    pub fn handle_reward<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            player.message(&s("Well done you have completed the Witches house quest"));
            let reward: QuestReward = Quest::WITCHS_HOUSE().get().reward();
            Functions::inc_qp(player, Some(reward.get_quest_points()), true);
            for xp_reward in reward.get_xp_rewards().each() {
                Functions::inc_stat(player, xp_reward.get_skill().id(), Some(xp_reward.get_base_xp()), Some(xp_reward.get_var_xp()));
            }
            player.get_cache().remove(&s("witch_gone"));
            player.get_cache().remove(&s("shapeshifter"));
            player.get_cache().remove(&s("found_magnet"));
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::BOY.id();
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::BOY.id() {
                match player.get_quest_stage_questinterface(&self.up()) {
                    0 => {
                        Functions::say_3(player, n, &arr!([s("Hello young man")])).await;
                        Functions::mes(&arr!([s("The boy sobs")]));
                        Functions::delay_1(3).await;
                        let first: i32 = Functions::multi_3(player, n, &arr!([s("What's the matter?"), s("Well if you're not going to answer, I'll go")])).await;
                        if first == 0 {
                            Functions::npcsay(player, n, &arr!([s("I've kicked my ball over that wall, into that garden"), s("The old lady who lives there is scary"), s("She's locked the ball in her wooden shed"), s("Can you get my ball back for me please")])).await;
                            let second: i32 = Functions::multi_4(player, n, false, &arr!([s("Ok, I'll see what I can do"), s("Get it back yourself")])).await;
                            if second == 0 {
                                Functions::say_3(player, n, &arr!([s("Ok I'll see what I can do")])).await;
                                Functions::npcsay(player, n, &arr!([s("Thankyou")])).await;
                                player.update_quest_stage(self.get_quest_id(), 1);
                            } else if second == 1 {
                                Functions::say_3(player, n, &arr!([s("Get it back yourself")])).await;
                            }
                        } else if first == 1 {
                            Functions::mes(&arr!([s("The boy sniffs slightly")]));
                            Functions::delay_1(3).await;
                        }
                    }
                    1 | 2 | 3 => {
                        if player.get_carried_items().has_catalog_id_2(ItemId::BALL.id(), &Optional::of(&Some(false))) {
                            Functions::say_3(player, n, &arr!([s("Hi I have got your ball back"), s("It was harder than I thought it would be")])).await;
                            Functions::npcsay(player, n, &arr!([s("Thankyou very much")])).await;
                            player.get_carried_items().remove(&Item::new(ItemId::BALL.id()));
                            if player.get_quest_stage(ServerConstantsQuests::WITCHS_HOUSE) == 3 {
                                player.send_quest_complete(ServerConstantsQuests::WITCHS_HOUSE).await;
                            }
                        } else {
                            Functions::npcsay(player, n, &arr!([s("Have you got my ball back yet?")])).await;
                            Functions::say_3(player, n, &arr!([s("Not yet")])).await;
                            Functions::npcsay(player, n, &arr!([s("Well it's in the shed in that garden")])).await;
                        }
                    }
                    -1 => {
                        Functions::npcsay(player, n, &arr!([s("Thankyou for getting my ball back")])).await;
                    }
                    _ => {}
                }
            }
        })
    }
    pub fn block_op_bound(&self, player: &Player, obj: &GameObject, click: Option<i32>) -> bool {
        return obj.get_id() == 69 || obj.get_id() == 70 && obj.get_x() == 358 || obj.get_id() == 71 && obj.get_y() == 495 || obj.get_id() == 73 && obj.get_x() == 351 || obj.get_id() == 72 && obj.get_x() == 356;
    }
    pub fn on_op_bound<'a>(&'a self, player: &'a Player, obj: &'a GameObject, click: Option<i32>) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == 69 {
                player.message(&s("The door is locked"));
            } else if obj.get_id() == 70 && obj.get_x() == 358 {
                Functions::do_door(obj, player);
            } else if obj.get_id() == 71 && obj.get_y() == 495 {
                if player.get_cache().has_key(&s("witch_spawned")) && player.get_quest_stage(self.get_quest_id()) == 2 {
                    if player.get_x() > 355 {
                        Functions::do_door(obj, player);
                    } else {
                        let witch: Npc = Functions::ifnearvisnpc(player, NpcId::NORA_T_HAG.id(), 5);
                        if !witch.is_null() {
                            witch.teleport(355, 494);
                            Functions::npcsay(player, &witch, &arr!([s("Oi what are you doing in my garden?")])).await;
                            Functions::npcsay(player, &witch, &arr!([s("Get out you pesky intruder")])).await;
                            Functions::mes(&arr!([s("Nora begins to cast a spell")]));
                            Functions::delay_1(3).await;
                            player.teleport_3(347, 616, true);
                            Functions::delnpc(&witch, false);
                            player.get_cache().remove(&s("witch_spawned"));
                            player.update_quest_stage_questinterface_int(&self.up(), 1);
                            player.get_cache().remove(&s("found_magnet"));
                        } else {
                            Functions::do_door(obj, player);
                            player.get_cache().remove(&s("witch_spawned"));
                        }
                    }
                    return;
                }
                if player.get_quest_stage_questinterface(&self.up()) > 1 || player.get_quest_stage(self.get_quest_id()) == -1 || player.get_x() == 355 {
                    Functions::do_door(obj, player);
                } else {
                    player.message(&s("The door won't open"));
                }
            } else if obj.get_id() == 73 && obj.get_x() == 351 {
                if player.get_quest_stage_questinterface(&self.up()) == 3 || player.get_quest_stage(self.get_quest_id()) == -1 {
                    Functions::do_door(obj, player);
                    return;
                } else if player.get_quest_stage_questinterface(&self.up()) < 2 {
                    Functions::mes(&arr!([s("The shed door is locked")]));
                    Functions::delay_1(3).await;
                    return;
                }
                let witch: Npc = Functions::ifnearvisnpc(player, NpcId::NORA_T_HAG.id(), 10);
                if !player.get_cache().has_key(&s("witch_spawned")) || witch.is_null() {
                    Functions::mes(&arr!([s("As you reach out to open the door you hear footsteps inside the house")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("The footsteps approach the back door")]));
                    Functions::delay_1(3).await;
                    Functions::addnpc_world_int_int_int_int(&player.get_world(), NpcId::NORA_T_HAG.id(), 356, 495, 60000);
                    if !player.get_cache().has_key(&s("witch_spawned")) {
                        player.get_cache().store(&s("witch_spawned"), Some(true));
                    }
                } else {
                    Functions::mes(&arr!([s("The shed door is locked")]));
                    Functions::delay_1(3).await;
                    witch.teleport(355, 494);
                    Functions::npcsay(player, &witch, &arr!([s("Oi what are you doing in my garden?")])).await;
                    Functions::npcsay(player, &witch, &arr!([s("Get out you pesky intruder")])).await;
                    Functions::mes(&arr!([s("Nora begins to cast a spell")]));
                    Functions::delay_1(3).await;
                    player.teleport_3(347, 616, true);
                    Functions::delnpc(&witch, false);
                    player.update_quest_stage_questinterface_int(&self.up(), 1);
                    player.get_cache().remove(&s("found_magnet"));
                }
            } else if obj.get_id() == 72 && obj.get_x() == 356 {
                let from_garden: bool = player.get_x() <= 355;
                Functions::do_door(obj, player);
                let witch: Npc = Functions::ifnearvisnpc(player, NpcId::NORA_T_HAG.id(), 5);
                if from_garden && player.get_cache().has_key(&s("witch_spawned")) && !witch.is_null() {
                    Functions::delay_1(3).await;
                    player.message(&s("Through a crack in the door, you see a witch enter the garden"));
                    witch.teleport(353, 492);
                    Functions::delay_1(4).await;
                    witch.teleport(351, 491);
                    player.message(&s("The witch disappears into the shed"));
                    Functions::npcsay(player, &witch, &arr!([s("How are you tonight my pretty?"), s("Would you like some food?"), s("Just wait there while I get some")])).await;
                    witch.teleport(353, 492);
                    witch.set_location_2(&Point::location(353, 492), true);
                    Functions::mes(&arr!([s("The witch passes  back through the garden again")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("Leaving the shed door unlocked")]));
                    Functions::delay_1(3).await;
                    Functions::delnpc(&witch, false);
                    player.get_cache().remove(&s("witch_spawned"));
                    player.update_quest_stage_questinterface_int(&self.up(), 3);
                }
            }
        })
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        return obj.get_id() == 255 || obj.get_id() == 256 && obj.get_x() == 363 || (obj.get_id() == WitchesHouse::WITCHES_HOUSE_CUPBOARD_OPEN || obj.get_id() == WitchesHouse::WITCHES_HOUSE_CUPBOARD_CLOSED) && obj.get_y() == 3328;
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == 255 {
                if !player.get_carried_items().has_catalog_id_2(ItemId::FRONT_DOOR_KEY.id(), &Optional::of(&Some(false))) {
                    player.message(&s("You find a key under the mat"));
                    Functions::give(player, ItemId::FRONT_DOOR_KEY.id(), 1);
                } else {
                    player.message(&s("You find nothing interesting"));
                }
            } else if obj.get_id() == 256 && obj.get_x() == 363 {
                let mut should_shock: bool = false;
                if self.wearing_metal_armour(player) {
                    player.message(&s("As your metal armour touches the gate you feel a shock"));
                    should_shock = true;
                } else if !self.wearing_insulating_gloves(player) {
                    player.message(&s("As your bare hands touch the gate you feel a shock"));
                    should_shock = true;
                }
                if should_shock {
                    let mut damage: i32 = 0;
                    if player.get_skills().get_level(Skill::HITS().get().id().unwrap()) < 20 {
                        damage = DataConversions::get_random().below(9) + 1;
                    } else {
                        damage = DataConversions::get_random().below(14) + 1;
                    }
                    player.damage(damage);
                } else {
                    Functions::do_gate(player, obj).await;
                }
            } else if (obj.get_id() == WitchesHouse::WITCHES_HOUSE_CUPBOARD_OPEN || obj.get_id() == WitchesHouse::WITCHES_HOUSE_CUPBOARD_CLOSED) && obj.get_y() == 3328 {
                if command.equals_ignore_case(&s("open")) {
                    Functions::open_cupboard(obj, player, WitchesHouse::WITCHES_HOUSE_CUPBOARD_OPEN);
                } else if command.equals_ignore_case(&s("close")) {
                    Functions::close_cupboard(obj, player, WitchesHouse::WITCHES_HOUSE_CUPBOARD_CLOSED);
                } else {
                    if !player.get_carried_items().has_catalog_id_2(ItemId::MAGNET.id(), &Optional::of(&Some(false))) {
                        player.message(&s("You find a magnet in the cupboard"));
                        Functions::give(player, ItemId::MAGNET.id(), 1);
                        if player.get_quest_stage_questinterface(&self.up()) > 0 {
                            player.get_cache().store(&s("found_magnet"), Some(true));
                        }
                    } else {
                        player.message(&s("You search the cupboard, but find nothing"));
                    }
                }
            }
        })
    }
    pub fn block_drop_obj(&self, player: &Player, inv_index: Option<i32>, item: &Item, from_inventory: Option<bool>) -> bool {
        return item.get_catalog_id() == ItemId::CHEESE.id() && player.get_location().in_bounds(356, 357, 494, 496);
    }
    pub fn on_drop_obj<'a>(&'a self, player: &'a Player, inv_index: Option<i32>, item: &'a Item, from_inventory: Option<bool>) -> Later<'a, ()> {
        Box::pin(async move {
            if item.get_catalog_id() == ItemId::CHEESE.id() && player.get_location().in_bounds(356, 357, 494, 496) {
                if player.get_quest_stage_questinterface(&self.up()) == -1 {
                    Functions::say_3(player, &null(), &arr!([s("I would rather eat it to be honest")])).await;
                    return;
                }
                player.get_carried_items().remove(&Item::new(ItemId::CHEESE.id()));
                Functions::mes(&arr!([s("A rat appears from a hole and eats the cheese")]));
                Functions::delay_1(3).await;
                let old_rat: Npc = Functions::ifnearvisnpc(player, NpcId::RAT_WITCHES_HOUSE.id(), 5);
                if !old_rat.is_null() {
                    player.get_world().get_server().get_game_event_handler().add(&WitchesHouseSingleEvent1::new(self, &old_rat, &player.get_world(), &null(), 640 * 30, &s("Witches House Rat Delay")));
                }
                Functions::addnpc(&player.get_world(), NpcId::RAT_WITCHES_HOUSE.id(), 356, 494);
            }
        })
    }
    pub fn block_use_npc(&self, player: &Player, npc: &Npc, item: &Item) -> bool {
        return item.get_catalog_id() == ItemId::MAGNET.id() && npc.get_id() == NpcId::RAT_WITCHES_HOUSE.id();
    }
    pub fn on_use_npc<'a>(&'a self, player: &'a Player, npc: &'a Npc, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if item.get_catalog_id() == ItemId::MAGNET.id() && npc.get_id() == NpcId::RAT_WITCHES_HOUSE.id() {
                if player.get_quest_stage_questinterface(&self.up()) == -1 {
                    return;
                }
                if !player.get_cache().has_key(&s("found_magnet")) {
                    player.message(&s("You need to get the magnet yourself to do this quest"));
                } else {
                    player.message(&s("You put the magnet on the rat"));
                    Functions::delnpc(npc, false);
                    Functions::mes(&arr!([s("The rat runs back into his hole")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("You hear a click and whirr")]));
                    Functions::delay_1(3).await;
                    player.get_carried_items().remove(&Item::new(ItemId::MAGNET.id()));
                    player.update_quest_stage(self.get_quest_id(), 2);
                }
            }
        })
    }
    pub fn block_kill_npc(&self, player: &Player, npc: &Npc) -> bool {
        return DataConversions::in_array(&arr!([NpcId::SHAPESHIFTER_HUMAN.id(), NpcId::SHAPESHIFTER_SPIDER.id(), NpcId::SHAPESHIFTER_BEAR.id(), NpcId::SHAPESHIFTER_WOLF.id()]), npc.get_id());
    }
    pub fn on_kill_npc<'a>(&'a self, player: &'a Player, npc: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            npc.reset_combat_event();
            if npc.get_id() >= NpcId::SHAPESHIFTER_WOLF.id() {
                player.message(&s("You finally kill the shapeshifter once and for all"));
                if !player.get_cache().has_key(&s("shapeshifter")) {
                    player.get_cache().store(&s("shapeshifter"), Some(true));
                }
                return;
            }
            let next_shape: Npc = Functions::addnpc_world_int_int_int_int(&player.get_world(), npc.get_id() + 1, npc.get_x(), npc.get_y(), 300000);
            player.message(&cat!("The shapeshifer turns into a ", self.npc_message(next_shape.get_id()), "!"));
            next_shape.start_combat(player);
        })
    }
    pub fn npc_message(&self, id: i32) -> Str {
        if id == NpcId::SHAPESHIFTER_SPIDER.id() {
            return s("spider");
        } else if id == NpcId::SHAPESHIFTER_BEAR.id() {
            return s("bear");
        } else if id == NpcId::SHAPESHIFTER_WOLF.id() {
            return s("wolf");
        }
        return s("");
    }
    pub fn on_attack_npc<'a>(&'a self, player: &'a Player, affectedmob: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if affectedmob.get_id() == NpcId::SHAPESHIFTER_HUMAN.id() && player.get_quest_stage(self.get_quest_id()) == -1 {
                player.message(&s("I have already done that quest"));
            }
        })
    }
    pub fn block_attack_npc(&self, player: &Player, n: &Npc) -> bool {
        if n.get_id() == NpcId::SHAPESHIFTER_HUMAN.id() && player.get_quest_stage(self.get_quest_id()) == -1 {
            return true;
        }
        return false;
    }
    pub fn block_take_obj(&self, player: &Player, i: &GroundItem) -> bool {
        if i.get_id() == ItemId::BALL.id() && i.get_x() == 351 && i.get_y() == 491 {
            if player.get_quest_stage(self.get_quest_id()) == -1 {
                return true;
            }
            if !player.get_cache().has_key(&s("shapeshifter")) {
                return true;
            }
        }
        return false;
    }
    pub fn on_take_obj<'a>(&'a self, player: &'a Player, i: &'a GroundItem) -> Later<'a, ()> {
        Box::pin(async move {
            if !player.get_cache().has_key(&s("shapeshifter")) {
                let shapeshifter: Npc = Functions::ifnearvisnpc(player, NpcId::SHAPESHIFTER_HUMAN.id(), 20);
                if !shapeshifter.is_null() {
                    shapeshifter.start_combat(player);
                    if DataConversions::random(0, 3) == 0 {
                        self.weaken_player(player);
                    }
                }
            } else if player.get_quest_stage(self.get_quest_id()) == -1 {
                Functions::say_3(player, &null(), &arr!([s("I'd better not take it, its not mine")])).await;
            }
        })
    }
    pub fn weaken_player(&self, player: &Player) {
        player.message(&s("The shapeshifter glares at you"));
        player.message(&s("You feel slightly weakened"));
        let stats: Array<i32> = arr!([Skill::ATTACK().get().id().unwrap(), Skill::DEFENSE().get().id().unwrap(), Skill::STRENGTH().get().id().unwrap()]);
        let send_update: bool = player.get_client_limitations().f().supports_skill_update.get();
        for affected_stat in stats.each() {
            let lower_by: i32 = f64::ceil(((player.get_skills().get_max_stat(affected_stat) - 4) as f64) / 15.0) as i32;
            let new_stat: i32 = i32::max(0, player.get_skills().get_level(affected_stat) - lower_by);
            player.get_skills().set_level_3(affected_stat, new_stat, send_update);
        }
        if !send_update {
            player.get_skills().send_update_all();
        }
    }
    pub fn wearing_insulating_gloves(&self, player: &Player) -> bool {
        return player.get_carried_items().get_equipment().has_equipped(ItemId::LEATHER_GLOVES.id()) || player.get_carried_items().get_equipment().has_equipped(ItemId::ICE_GLOVES.id());
    }
    pub fn wearing_metal_armour(&self, player: &Player) -> bool {
        if self.wearing_insulating_gloves(player) {
            return false;
        }
        let mut is_wearing_metal: bool = false;
        for item_id in WitchesHouse::METAL_ARMOURS().get().each() {
            is_wearing_metal |= player.get_carried_items().get_equipment().has_equipped(item_id);
            if is_wearing_metal {
                break;
            }
        }
        return is_wearing_metal;
    }
}

class! {
    pub WitchesHouseSingleEvent1(WitchesHouseSingleEvent1Fields): SingleEvent, "com.openrsc.server.plugins.authentic.quests.members.WitchesHouse$1" [] {
        outer: WitchesHouse,
        c_old_rat: Npc,
    }
    methods {
        SINGLE_EVENT_ACTION: fn(&Obj) = |this| WitchesHouseSingleEvent1::of(this).action();
    }
}

impl WitchesHouseSingleEvent1 {
    pub fn new(outer: &WitchesHouse, c_old_rat: &Npc, world: &World, owner: &Player, delay: i32, descriptor: &Str) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.f().c_old_rat.set(c_old_rat.clone());
        this.init(world, owner, delay, descriptor);
        this
    }
    pub fn init(&self, world: &World, owner: &Player, delay: i32, descriptor: &Str) {
        SingleEvent::init(self, world, owner, delay, descriptor);
    }
    pub fn action(&self) {
        self.f().c_old_rat.get().remove();
    }
}
