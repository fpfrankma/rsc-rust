// Translated from com.openrsc.server.plugins.authentic.quests.members.MerlinsCrystal by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub MerlinsCrystal(MerlinsCrystalFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.MerlinsCrystal" [QuestInterface, TalkNpcTrigger, OpLocTrigger, OpBoundTrigger, KillNpcTrigger, UseLocTrigger, DropObjTrigger] {
    }
    methods {
        QUEST_INTERFACE_GET_QUEST_ID: fn(&Obj) -> i32 = |this| MerlinsCrystal::of(this).get_quest_id();
        QUEST_INTERFACE_GET_QUEST_NAME: fn(&Obj) -> Str = |this| MerlinsCrystal::of(this).get_quest_name();
        QUEST_INTERFACE_GET_QUEST_POINTS: fn(&Obj) -> i32 = |this| MerlinsCrystal::of(this).get_quest_points();
        QUEST_INTERFACE_IS_MEMBERS: fn(&Obj) -> bool = |this| MerlinsCrystal::of(this).is_members();
        QUEST_INTERFACE_HANDLE_REWARD: for<'b> fn(&'b Obj, &'b Player) -> Later<'b, ()> = |this, player| MerlinsCrystal::of(this).handle_reward(player);
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| MerlinsCrystal::of(this).block_op_loc(player, obj, command);
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, command| MerlinsCrystal::of(this).on_op_loc(player, obj, command);
        KILL_NPC_TRIGGER_BLOCK_KILL_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| MerlinsCrystal::of(this).block_kill_npc(player, n);
        KILL_NPC_TRIGGER_ON_KILL_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, npc| MerlinsCrystal::of(this).on_kill_npc(player, npc);
        USE_LOC_TRIGGER_BLOCK_USE_LOC: fn(&Obj, &Player, &GameObject, &Item) -> bool = |this, player, obj, item| MerlinsCrystal::of(this).block_use_loc(player, obj, item);
        USE_LOC_TRIGGER_ON_USE_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Item) -> Later<'b, ()> = |this, player, obj, item| MerlinsCrystal::of(this).on_use_loc(player, obj, item);
        OP_BOUND_TRIGGER_BLOCK_OP_BOUND: fn(&Obj, &Player, &GameObject, Option<i32>) -> bool = |this, player, obj, click| MerlinsCrystal::of(this).block_op_bound(player, obj, click);
        OP_BOUND_TRIGGER_ON_OP_BOUND: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, Option<i32>) -> Later<'b, ()> = |this, player, obj, click| MerlinsCrystal::of(this).on_op_bound(player, obj, click);
        DROP_OBJ_TRIGGER_BLOCK_DROP_OBJ: fn(&Obj, &Player, Option<i32>, &Item, Option<bool>) -> bool = |this, player, inv_index, item, from_inventory| MerlinsCrystal::of(this).block_drop_obj(player, inv_index, item, from_inventory);
        DROP_OBJ_TRIGGER_ON_DROP_OBJ: for<'b> fn(&'b Obj, &'b Player, Option<i32>, &'b Item, Option<bool>) -> Later<'b, ()> = |this, player, inv_index, item, from_inventory| MerlinsCrystal::of(this).on_drop_obj(player, inv_index, item, from_inventory);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| MerlinsCrystal::of(this).block_talk_npc(player, n);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| MerlinsCrystal::of(this).on_talk_npc(player, n);
    }
}

impl MerlinsCrystal {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn get_quest_id(&self) -> i32 {
        return ServerConstantsQuests::MERLINS_CRYSTAL;
    }
    pub fn get_quest_name(&self) -> Str {
        return s("Merlin's crystal (members)");
    }
    pub fn get_quest_points(&self) -> i32 {
        return Quest::MERLINS_CRYSTAL().get().reward().get_quest_points();
    }
    pub fn is_members(&self) -> bool {
        return true;
    }
    pub fn handle_reward<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            player.get_cache().remove(&s("magic_words"));
            Functions::mez(&arr!([s("WellDoneYouHaveCompletedMerlinsCrystal")]));
            let reward: QuestReward = Quest::MERLINS_CRYSTAL().get().reward();
            for xp_reward in reward.get_xp_rewards().each() {
                Functions::inc_stat(player, xp_reward.get_skill().id(), Some(xp_reward.get_base_xp()), Some(xp_reward.get_var_xp()));
            }
            Functions::inc_qp(player, Some(reward.get_quest_points()), true);
        })
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        return obj.get_id() == 292 || obj.get_id() == 293 || obj.get_id() == 291 || obj.get_id() == 296 && obj.get_y() == 366 && command.equals_ignore_case(&s("search")) || obj.get_id() == 295;
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == 292 || obj.get_id() == 293 {
                let arhein: Npc = Functions::ifnearvisnpc(player, NpcId::ARHEIN.id(), 10);
                if player.get_quest_stage_questinterface(&self.up()) >= 0 && player.get_quest_stage_questinterface(&self.up()) < 2 {
                    Functions::mez(&arr!([s("MerlinsCrystalIHaveNoReasonToDoThat")]));
                } else if !arhein.is_null() {
                    Functions::npcsay(player, &arhein, &arr!([player.get_text(&s("MerlinsCrystalArheinOiGetAwayFromThere"))])).await;
                } else {
                    player.teleport_3(456, 3352, false);
                    Functions::mez(&arr!([s("MerlinsCrystalYouHideAwayInTheShip")]));
                    Functions::delay_1(2).await;
                    Functions::mez(&arr!([s("MerlinsCrystalTheShipStartsToMove")]));
                    Functions::delay_1(5).await;
                    Functions::mez(&arr!([s("MerlinsCrystalYouAreOutAtSea")]));
                    Functions::delay_1(5).await;
                    Functions::mez(&arr!([s("MerlinsCrystalTheShipComesToAStop")]));
                    player.teleport_3(456, 520, false);
                    Functions::mez(&arr!([s("MerlinsCrystalYouSneakOutOfTheShip")]));
                    Functions::delay_1(3).await;
                }
            } else if obj.get_id() == 291 {
                Functions::mez(&arr!([s("MerlinsCrystalThereAreBucketsInCrate")]));
                Functions::delay_1(2).await;
                Functions::mez(&arr!([s("MerlinsCrystalWouldYouLikeABucket")]));
                let opt: i32 = Functions::multi(player, &arr!([player.get_text(&s("CapitalYes0")), player.get_text(&s("CapitalNo0"))])).await;
                if opt == 0 {
                    Functions::mez(&arr!([s("MerlinsCrystalYouTakeABucket")]));
                    Functions::give(player, ItemId::BUCKET.id(), 1);
                }
            } else if obj.get_id() == 296 {
                Functions::mez(&arr!([s("MerlinsCrystalYouFindASmallInscription")]));
                Functions::delay_1(3).await;
                Functions::mez(&arr!([s("MerlinsCrystalSnarthonCandtrickTermanto")]));
                Functions::delay_1(3).await;
                if !player.get_cache().has_key(&s("magic_words")) {
                    player.get_cache().store(&s("magic_words"), Some(true));
                }
            } else if obj.get_id() == 295 {
                player.teleport(player.get_x(), player.get_y() + 944);
                Functions::mez(&arr!([s("YouClimbUpTheLadder")]));
                if player.get_quest_stage_questinterface(&self.up()) >= 0 && player.get_quest_stage_questinterface(&self.up()) < 3 || !player.get_cache().has_key(&s("lady_test")) {
                    return;
                }
                Functions::delay().await;
                let mut lady: Npc = Functions::ifnearvisnpc(player, NpcId::LADY_UPSTAIRS.id(), 5);
                if lady.is_null() {
                    lady = Functions::addnpc_world_int_int_int_int(&player.get_world(), NpcId::LADY_UPSTAIRS.id(), 279, 1576, TimeUnit::SECONDS.to_millis(74) as i32);
                }
                Functions::delay().await;
                if !lady.is_null() {
                    Functions::say_3(player, &lady, &arr!([s("Hello I am here, can I have Excalibur yet?")])).await;
                    Functions::npcsay(player, &lady, &arr!([s("I don't think you are worthy enough"), s("Come back when you are a better person")])).await;
                }
            }
        })
    }
    pub fn block_kill_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::SIR_MORDRED.id();
    }
    pub fn on_kill_npc<'a>(&'a self, player: &'a Player, npc: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if player.get_quest_stage_questinterface(&self.up()) > 0 {
                if !npc.get_combat_event().is_null() {
                    npc.get_combat_event().reset_combat();
                }
                npc.get_skills().set_level(Skill::HITS().get().id().unwrap(), npc.get_def().f().hits.get());
                let mut le_faye: Npc = Functions::ifnearvisnpc(player, NpcId::MORGAN_LE_FAYE.id(), 8);
                if le_faye.is_null() {
                    le_faye = Functions::addnpc_world_int_int_int_int(&player.get_world(), NpcId::MORGAN_LE_FAYE.id(), 461, 2407, TimeUnit::SECONDS.to_millis(63) as i32);
                }
                Functions::delay().await;
                Functions::npcsay(player, &le_faye, &arr!([s("Please spare my son")])).await;
                let option: i32 = Functions::multi_3(player, &le_faye, &arr!([s("Tell me how to untrap Merlin and I might"), s("No he deserves to die"), s("OK then")])).await;
                if option == 0 {
                    if player.get_quest_stage_questinterface(&self.up()) == 2 {
                        player.update_quest_stage_questinterface_int(&self.up(), 3);
                    }
                    Functions::npcsay(player, &le_faye, &arr!([s("You have guessed correctly that I'm responsible for that")])).await;
                    Functions::npcsay(player, &le_faye, &arr!([s("I suppose I can live with that fool Merlin being loose")])).await;
                    Functions::npcsay(player, &le_faye, &arr!([s("for the sake of my son")])).await;
                    Functions::npcsay(player, &le_faye, &arr!([s("Setting him free won't be easy though")])).await;
                    Functions::npcsay(player, &le_faye, &arr!([s("You will need to find a pentagram as close to the crystal as you can find")])).await;
                    Functions::npcsay(player, &le_faye, &arr!([s("You will need to drop some bats bones in the pentagram")])).await;
                    Functions::npcsay(player, &le_faye, &arr!([s("while holding a black candle")])).await;
                    Functions::npcsay(player, &le_faye, &arr!([s("This will summon the demon Thrantax")])).await;
                    Functions::npcsay(player, &le_faye, &arr!([s("You will need to bind him with magic words")])).await;
                    Functions::npcsay(player, &le_faye, &arr!([s("Then you will need the sword Excalibur with which the spell was bound")])).await;
                    Functions::npcsay(player, &le_faye, &arr!([s("Shatter the crystal with Excalibur")])).await;
                    let sub_opt: i32 = Functions::multi_3(player, &le_faye, &arr!([s("So where can I find Excalibur?"), s("OK I will do all that"), s("What are the magic words?")])).await;
                    if sub_opt == 0 {
                        Functions::npcsay(player, &le_faye, &arr!([s("The lady of the lake has it")])).await;
                        Functions::npcsay(player, &le_faye, &arr!([s("I don't know if she will give it you though")])).await;
                        Functions::npcsay(player, &le_faye, &arr!([s("She can be rather temperamental")])).await;
                        let sub_opt2: i32 = Functions::multi_4(player, &le_faye, false, &arr!([s("OK I will go do all that"), s("What are the magic words?")])).await;
                        if sub_opt2 == 0 {
                            Functions::say_3(player, &le_faye, &arr!([s("OK I will do all that")])).await;
                            player.message(&s("Morgan Le Faye vanishes"));
                        } else if sub_opt2 == 1 {
                            Functions::say_3(player, &le_faye, &arr!([s("What are the magic words?")])).await;
                            Functions::npcsay(player, &le_faye, &arr!([s("You will find the magic words at the base of one of the chaos altars")])).await;
                            Functions::npcsay(player, &le_faye, &arr!([s("Which chaos altar I cannot remember")])).await;
                        }
                    } else if sub_opt == 1 {
                        player.message(&s("Morgan Le Faye vanishes"));
                    } else if sub_opt == 2 {
                        Functions::npcsay(player, &le_faye, &arr!([s("You will find the magic words at the base of one of the chaos altars")])).await;
                        Functions::npcsay(player, &le_faye, &arr!([s("Which chaos altar I cannot remember")])).await;
                    }
                    Mob::f(npc).killed.set(false);
                } else if option == 1 {
                    player.message(&s("You kill Mordred"));
                    npc.remove();
                    return;
                } else if option == 2 {
                    player.message(&s("Morgan Le Faye vanishes"));
                    Mob::f(npc).killed.set(false);
                } else if option == -1 {
                    Mob::f(npc).killed.set(false);
                }
                Mob::f(npc).killed.set(false);
            } else {
                player.get_world().register_item(&GroundItem::new_6(&player.get_world(), ItemId::BONES.id(), npc.get_x(), npc.get_y(), 1, player));
                npc.remove();
            }
        })
    }
    pub fn block_use_loc(&self, player: &Player, obj: &GameObject, item: &Item) -> bool {
        return obj.get_id() == 294 || obj.get_id() == 287 && item.get_catalog_id() == ItemId::EXCALIBUR.id();
    }
    pub fn on_use_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == 294 {
                if item.get_catalog_id() == ItemId::INSECT_REPELLANT.id() {
                    Functions::mes(&arr!([s("you squirt insect repellant on the beehive")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("You see bees leaving the hive")]));
                    Functions::delay_1(3).await;
                    if !player.get_cache().has_key(&s("squirt")) {
                        player.get_cache().store(&s("squirt"), Some(true));
                    }
                } else if item.get_catalog_id() == ItemId::BUCKET.id() {
                    Functions::mes(&arr!([s("You try to get some wax from the beehive")]));
                    Functions::delay_1(3).await;
                    if player.get_cache().has_key(&s("squirt")) {
                        Functions::mes(&arr!([s("You get some wax from the hive")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("The bees fly back to the hive as the repellant wears off")]));
                        Functions::delay_1(3).await;
                        player.get_carried_items().remove(&Item::new(ItemId::BUCKET.id()));
                        Functions::give(player, ItemId::WAX_BUCKET.id(), 1);
                        player.get_cache().remove(&s("squirt"));
                    } else {
                        player.message(&s("Suddenly bees fly out of the hive and sting you"));
                        player.damage(2);
                    }
                }
            } else if obj.get_id() == 287 && item.get_catalog_id() == ItemId::EXCALIBUR.id() {
                if player.get_quest_stage_questinterface(&self.up()) == 4 {
                    Functions::mes(&arr!([s("The crystal shatters")]));
                    Functions::delay_1(3).await;
                    player.get_world().unregister_game_object(obj);
                    player.get_world().delayed_spawn_object(&obj.get_loc(), TimeUnit::SECONDS.to_millis(32) as i32);
                    let merlin: Npc = Functions::ifnearvisnpc(player, NpcId::MERLIN_CRYSTAL.id(), 10);
                    if !merlin.is_null() {
                        Functions::npcsay(player, &merlin, &arr!([s("Thankyou thankyou"), s("It's not fun being trapped in a giant crystal"), s("Go speak to King Arthur, I'm sure he'll reward you")])).await;
                        player.message(&s("You have set Merlin free now talk to king arthur"));
                        player.update_quest_stage_questinterface_int(&self.up(), 5);
                    }
                } else {
                    player.message(&s("Nothing interesting happens"));
                }
            }
        })
    }
    pub fn block_op_bound(&self, player: &Player, obj: &GameObject, click: Option<i32>) -> bool {
        return obj.get_x() == 277 && obj.get_y() == 632;
    }
    pub fn on_op_bound<'a>(&'a self, player: &'a Player, obj: &'a GameObject, click: Option<i32>) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_x() == 277 && obj.get_y() == 632 {
                if player.get_quest_stage_questinterface(&self.up()) >= 0 && player.get_quest_stage_questinterface(&self.up()) < 3 || !player.get_cache().has_key(&s("lady_test")) {
                    Functions::do_door(obj, player);
                    return;
                } else {
                    let mut beggar: Npc = Functions::ifnearvisnpc(player, NpcId::BEGGAR.id(), 5);
                    if beggar.is_null() {
                        beggar = Functions::addnpc_world_int_int_int_int(&player.get_world(), NpcId::BEGGAR.id(), 276, 631, TimeUnit::SECONDS.to_millis(74) as i32);
                    }
                    Functions::delay().await;
                    if !beggar.is_null() {
                        Functions::npcsay(player, &beggar, &arr!([s("Please sir, me and my family are starving"), s("Could you possibly give me a loaf of bread?")])).await;
                        let opt: i32 = Functions::multi_3(player, &beggar, &arr!([s("Yes certainly"), s("No I don't have any bread with me")])).await;
                        if opt == 0 {
                            if !player.get_carried_items().has_catalog_id(ItemId::BREAD.id()) {
                                Functions::say_3(player, &beggar, &arr!([s("Except that I don't have any bread at the moment")])).await;
                                Functions::npcsay(player, &beggar, &arr!([s("Well if you get some you know where to come")])).await;
                                Functions::do_door(obj, player);
                                beggar.remove();
                            } else {
                                Functions::mes(&arr!([s("You give the bread to the beggar")]));
                                Functions::delay_1(3).await;
                                player.get_carried_items().remove(&Item::new(ItemId::BREAD.id()));
                                Functions::npcsay(player, &beggar, &arr!([s("Thankyou very much")])).await;
                                if player.get_cache().has_key(&s("lady_test")) {
                                    player.message(&s("The beggar has turned into the lady of the lake!"));
                                    let lady: Npc = Functions::changenpc(&beggar, NpcId::LADY_GROUND.id(), true);
                                    self.delayed_remove_lady(player, &lady);
                                    Functions::npcsay(player, &lady, &arr!([s("Well done you have passed my test"), s("Here is Excalibur, guard it well")])).await;
                                    Functions::give(player, ItemId::EXCALIBUR.id(), 1);
                                    player.get_cache().remove(&s("lady_test"));
                                } else {
                                    Functions::do_door(obj, player);
                                    beggar.remove();
                                }
                            }
                        } else if opt == 1 {
                            Functions::npcsay(player, &beggar, &arr!([s("Well if you get some you know where to come")])).await;
                            Functions::do_door(obj, player);
                            beggar.remove();
                        }
                    } else {
                        Functions::do_door(obj, player);
                    }
                }
            }
        })
    }
    pub fn delayed_remove_lady(&self, player: &Player, n: &Npc) {
        let result1: Result<Flow<()>, Throwable> = attempt(|| {
            player.get_world().get_server().get_game_event_handler().add(&MerlinsCrystalSingleEvent1::new(self, n, &player.get_world(), &null(), 640 * 116, &s("Lady Lakes Bread Delayed Remove"), DuplicationStrategy::ALLOW_MULTIPLE));
            Flow::Next
        });
        match result1 {
            Ok(Flow::Next) => {}
            Ok(_) => unreachable!(),
            Err(thrown) => {
                {
                    let e = thrown;
                }
            }
        }
    }
    pub fn block_drop_obj(&self, player: &Player, inv_index: Option<i32>, item: &Item, from_inventory: Option<bool>) -> bool {
        return player.get_x() == 448 && player.get_y() == 435 && item.get_catalog_id() == ItemId::BAT_BONES.id() && player.get_cache().has_key(&s("magic_words")) && player.get_carried_items().has_catalog_id_2(ItemId::LIT_BLACK_CANDLE.id(), &Optional::of(&Some(false)));
    }
    pub fn on_drop_obj<'a>(&'a self, player: &'a Player, inv_index: Option<i32>, item: &'a Item, from_inventory: Option<bool>) -> Later<'a, ()> {
        Box::pin(async move {
            let n: Npc = Functions::addnpc_world_int_int_int_int(&player.get_world(), NpcId::THRANTAX.id(), 448, 435, TimeUnit::SECONDS.to_millis(63) as i32);
            n.display_npc_teleport_bubble(n.get_x(), n.get_y());
            player.message(&s("Suddenly a demon appears"));
            Functions::say_3(player, &null(), &arr!([s("Now what were those magic words?")])).await;
            let opt: i32 = Functions::multi_4(player, &n, false, &arr!([s("Snarthtrick Candanto Termon"), s("Snarthon Candtrick Termanto"), s("Snarthanto Candon Termtrick")])).await;
            if opt == 1 {
                Functions::say_3(player, &n, &arr!([s("Snarthon Candtrick Termanto")])).await;
                Functions::npcsay(player, &n, &arr!([s("rarrrrgh"), s("You have me in your control"), s("What do you wish of me?"), s("So that I may return to the nether regions")])).await;
                Functions::say_3(player, &n, &arr!([s("I wish to free Merlin from his giant crystal")])).await;
                Functions::npcsay(player, &n, &arr!([s("rarrrrgh"), s("It is done, you can now shatter Merlins crystal with Excalibur")])).await;
                n.remove();
                player.update_quest_stage_questinterface_int(&self.up(), 4);
                return;
            }
            if opt == 0 {
                Functions::say_3(player, &n, &arr!([s("Snarthtrick Candato Termon")])).await;
            } else if opt == 2 {
                Functions::say_3(player, &n, &arr!([s("Snarthanto Candon Termtrick")])).await;
            }
            n.get_update_flags().set_chat_message(&ChatMessage::new_mob_string_mob(&n, &s("rarrrrgh"), player));
            if player.get_carried_items().has_catalog_id_2(ItemId::LIT_BLACK_CANDLE.id(), &Optional::of(&Some(false))) {
                player.get_carried_items().remove(&Item::new(ItemId::LIT_BLACK_CANDLE.id()));
            }
            n.start_combat(player);
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::KING_ARTHUR.id() && !player.get_location().in_varrock() || n.get_id() == NpcId::SIR_GAWAIN.id() || n.get_id() == NpcId::SIR_LANCELOT.id();
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::KING_ARTHUR.id() && !player.get_location().in_varrock() {
                match player.get_quest_stage(ServerConstantsQuests::THE_HOLY_GRAIL) {
                    1 | 2 | 3 | 5 => {
                        Functions::npcsay(player, n, &arr!([s("How goes thy quest?")])).await;
                        if player.get_carried_items().has_catalog_id_2(ItemId::HOLY_GRAIL.id(), &Optional::of(&Some(false))) {
                            Functions::say_3(player, n, &arr!([s("I have retrieved the grail")])).await;
                            Functions::npcsay(player, n, &arr!([s("wow incredible you truly are a splendid knight")])).await;
                            player.get_carried_items().remove(&Item::new(ItemId::HOLY_GRAIL.id()));
                            player.send_quest_complete(ServerConstantsQuests::THE_HOLY_GRAIL).await;
                        } else {
                            Functions::say_3(player, n, &arr!([s("I am making progress"), s("But I have not recovered the grail yet")])).await;
                            Functions::npcsay(player, n, &arr!([s("Well the grail is very elusive"), s("It may take some perserverance")])).await;
                            if player.get_quest_stage(ServerConstantsQuests::THE_HOLY_GRAIL) == 1 {
                                Functions::npcsay(player, n, &arr!([s("As I said before speak to Merlin"), s("in the workshop by the library")])).await;
                            }
                        }
                        return;
                    }
                    4 => {
                        Functions::say_3(player, n, &arr!([s("Hello, do you have a knight named Sir Percival?")])).await;
                        Functions::npcsay(player, n, &arr!([s("Ah yes I remember, young percival"), s("He rode off on a quest a couple of months ago"), s("We are getting a bit worried, he's not back yet"), s("He was going to try and recover the golden boots of Arkaneeses")])).await;
                        Functions::say_3(player, n, &arr!([s("Any idea which way that would be?")])).await;
                        Functions::npcsay(player, n, &arr!([s("Not exactly"), s("We discovered, some magic golden feathers"), s("They are said to point the way to the boots"), s("they certainly point somewhere"), s("just blowing gently on them"), s("Will make them show the way to go")])).await;
                        if !player.get_carried_items().has_catalog_id_2(ItemId::MAGIC_GOLDEN_FEATHER.id(), &Optional::of(&Some(false))) {
                            player.message(&s("King arthur gives you a feather"));
                            Functions::give(player, ItemId::MAGIC_GOLDEN_FEATHER.id(), 1);
                        }
                        return;
                    }
                    -1 => {
                        Functions::npcsay(player, n, &arr!([s("Thankyou for retrieving the grail"), s("You shall be long remembered"), s("As one of the greatest heros"), s("Amongst the knights of the round table")])).await;
                        return;
                    }
                    _ => {}
                }
                match player.get_quest_stage_questinterface(&self.up()) {
                    0 | 1 | 2 | 3 | 4 => {
                        Functions::npcsay(player, n, &arr!([s("Welcome to the court of King Arthur")])).await;
                        Functions::npcsay(player, n, &arr!([s("I am King Arthur")])).await;
                        let option: i32 = Functions::multi_4(player, n, false, &arr!([s("I want to become a knight of the round table"), s("So what are you doing in Runescape?"), s("Thankyou very much")])).await;
                        if option == 0 {
                            Functions::say_3(player, n, &arr!([s("I want to become a knight of the round table")])).await;
                            Functions::npcsay(player, n, &arr!([s("Well I think you need to go on a quest to prove yourself worthy"), s("My knights like a good quest"), s("Unfortunately our current quest is to rescue Merlin"), s("Back in England he got himself trapped in some sort of magical Crystal"), s("We've moved him from the cave we found him in"), s("He's upstairs in his tower")])).await;
                            Functions::say_3(player, n, &arr!([s("I will see what I can do then")])).await;
                            Functions::npcsay(player, n, &arr!([s("Talk to my knights if you need any help")])).await;
                            if player.get_quest_stage_questinterface(&self.up()) == 0 {
                                player.update_quest_stage(ServerConstantsQuests::MERLINS_CRYSTAL, 1);
                            }
                        } else if option == 1 {
                            Functions::say_3(player, n, &arr!([s("So what are you doing in Runescape")])).await;
                            Functions::npcsay(player, n, &arr!([s("Well legend says we will return to Britain in it's time of greatest need")])).await;
                            Functions::npcsay(player, n, &arr!([s("But that's not for quite a while")])).await;
                            Functions::npcsay(player, n, &arr!([s("So we've moved the whole outfit here for now")])).await;
                            Functions::npcsay(player, n, &arr!([s("We're passing the time in Runescape")])).await;
                        } else if option == 2 {
                            Functions::say_3(player, n, &arr!([s("thankyou very much")])).await;
                        }
                    }
                    5 => {
                        Functions::say_3(player, n, &arr!([s("I have freed Merlin from his crystal")])).await;
                        Functions::npcsay(player, n, &arr!([s("Ah a good job well done"), s("I knight thee"), s("You are now a knight of the round table")])).await;
                        player.send_quest_complete(ServerConstantsQuests::MERLINS_CRYSTAL).await;
                    }
                    -1 => {
                        Functions::say_3(player, n, &arr!([s("Now i am a knight of the round table"), s("Do you have anymore quests for me?")])).await;
                        Functions::npcsay(player, n, &arr!([s("Aha, I'm glad you are here"), s("I am sending out various knights on an important quest"), s("I was wondering if you too would like to take up this quest?")])).await;
                        let q: i32 = Functions::multi_3(player, n, &arr!([s("Tell me of this quest"), s("I am weary of questing for the time being")])).await;
                        if q == 0 {
                            Functions::npcsay(player, n, &arr!([s("Well we recently found out"), s("The holy grail has passed into the runescape world"), s("This is most fortuitous"), s("None of my knights ever did return with it last time"), s("Now we have the opportunity to give it another go"), s("Maybe this time we will have more luck")])).await;
                            let start_holy: i32 = Functions::multi_3(player, n, &arr!([s("I'd enjoy trying that"), s("I may come back and try that later")])).await;
                            if start_holy == 0 {
                                Functions::npcsay(player, n, &arr!([s("Go speak to Merlin"), s("He may be able to give a better clue as to where it is"), s("Now you have freed him from the crystal"), s("He has set up his workshop in the room next to the library")])).await;
                                player.update_quest_stage(ServerConstantsQuests::THE_HOLY_GRAIL, 1);
                            } else if start_holy == 1 {
                                Functions::npcsay(player, n, &arr!([s("Be sure that you come speak to me soon then")])).await;
                            }
                        } else if q == 1 {
                            Functions::npcsay(player, n, &arr!([s("Maybe later then")])).await;
                            Functions::say_3(player, n, &arr!([s("Maybe so")])).await;
                        }
                    }
                    _ => {}
                }
            } else if n.get_id() == NpcId::SIR_GAWAIN.id() {
                if player.get_cache().has_key(&s("talked_to_gawain")) {
                    Functions::npcsay(player, n, &arr!([s("Good day to you sir")])).await;
                    let option: i32 = Functions::multi_3(player, n, &arr!([s("Any idea how to get into Morgan Le Faye's stronghold?"), s("Hello again")])).await;
                    if option == 0 {
                        Functions::npcsay(player, n, &arr!([s("No you've got me stumped there")])).await;
                    }
                    return;
                }
                match player.get_quest_stage_questinterface(&self.up()) {
                    0 | 2 | 3 | 4 | 5 => {
                        Functions::npcsay(player, n, &arr!([s("Good day to you sir")])).await;
                        let opt: i32 = Functions::multi_4(player, n, false, &arr!([s("Good day"), s("Know you of any quests Sir knight?")])).await;
                        if opt == 0 {
                            Functions::say_3(player, n, &arr!([s("good day")])).await;
                        } else if opt == 1 {
                            Functions::say_3(player, n, &arr!([s("Know you of any quests sir knight?")])).await;
                            Functions::npcsay(player, n, &arr!([s("The king is the man to talk to if you want a quest")])).await;
                        }
                    }
                    1 => {
                        Functions::npcsay(player, n, &arr!([s("Good day to you sir")])).await;
                        let option: i32 = Functions::multi_4(player, n, false, &arr!([s("Good day"), s("Any ideas on how to get Merlin out that crystal?"), s("Do you know how Merlin got trapped")])).await;
                        if option == 0 {
                            Functions::say_3(player, n, &arr!([s("good day")])).await;
                        } else if option == 1 {
                            Functions::say_3(player, n, &arr!([s("Any ideas on how to get Merlin out that crystal?")])).await;
                            Functions::npcsay(player, n, &arr!([s("I'm a little stumped myself"), s("We've tried opening it with anything and everything")])).await;
                        } else if option == 2 {
                            Functions::say_3(player, n, &arr!([s("Do you know how Merlin got trapped?")])).await;
                            Functions::npcsay(player, n, &arr!([s("I would guess this is the work of the evil Morgan Le Faye")])).await;
                            Functions::say_3(player, n, &arr!([s("And where can I find her?")])).await;
                            Functions::npcsay(player, n, &arr!([s("She lives in her stronghold to the south of here")])).await;
                            Functions::npcsay(player, n, &arr!([s("Guarded by some renegade knights led by Sir Mordred")])).await;
                            player.get_cache().store(&s("talked_to_gawain"), Some(true));
                            let sub_option: i32 = Functions::multi_3(player, n, &arr!([s("Any idea how to get into Morgan Le Faye's stronghold?"), s("Thankyou for the information")])).await;
                            if sub_option == 0 {
                                Functions::npcsay(player, n, &arr!([s("No you've got me stumped there")])).await;
                            }
                        }
                    }
                    -1 => {
                        Functions::npcsay(player, n, &arr!([s("Good day to you sir")])).await;
                        let ope: i32 = Functions::multi_4(player, n, false, &arr!([s("Good day"), s("Know you of any quests Sir knight?")])).await;
                        if ope == 0 {
                            Functions::say_3(player, n, &arr!([s("good day")])).await;
                        } else if ope == 1 {
                            Functions::say_3(player, n, &arr!([s("Know you of any quests sir knight?")])).await;
                            Functions::npcsay(player, n, &arr!([s("I think you've done the main quest we were on right now")])).await;
                        }
                    }
                    _ => {}
                }
            } else if n.get_id() == NpcId::SIR_LANCELOT.id() {
                match player.get_quest_stage_questinterface(&self.up()) {
                    0 | 1 => {
                        Functions::npcsay(player, n, &arr!([s("Greetings I am Sir Lancelot the greatest knight in the land"), s("What do you want?")])).await;
                        if player.get_cache().has_key(&s("talked_to_gawain")) {
                            let opt: i32 = Functions::multi_4(player, n, false, &arr!([s("I want to get Merlin out of the crystal"), s("You're a little full of yourself aren't you?"), s("Any ideas on how to get into Morgan Le Faye's stronghold?")])).await;
                            if opt == 0 {
                                Functions::say_3(player, n, &arr!([s("I want to get Merlin out of the crystal")])).await;
                                Functions::npcsay(player, n, &arr!([s("Well the knights of the round table can't manage it"), s("I can't see how a commoner like you could succeed where we have failed")])).await;
                            } else if opt == 1 {
                                Functions::say_3(player, n, &arr!([s("You're a little full of yourself aren't you?")])).await;
                                Functions::npcsay(player, n, &arr!([s("I have every right to be proud of myself"), s("My prowess in battle is world renowned")])).await;
                            } else if opt == 2 {
                                Functions::say_3(player, n, &arr!([s("Any ideas on how to get into Morgan Le Fayes's stronghold")])).await;
                                Functions::npcsay(player, n, &arr!([s("That stronghold is built in a strong defensive position"), s("It's on a big rock sticking out into the sea"), s("There are two ways in that I know of, the large heavy front doors"), s("And the sea entrance, only penetrable by boat"), s("They take all their deliveries by boat")])).await;
                                player.update_quest_stage(ServerConstantsQuests::MERLINS_CRYSTAL, 2);
                                player.get_cache().remove(&s("talked_to_gawain"));
                            }
                        } else {
                            let opt: i32 = Functions::multi_3(player, n, &arr!([s("I want to get Merlin out of the crystal"), s("You're a little full of yourself aren't you?")])).await;
                            if opt == 0 {
                                Functions::npcsay(player, n, &arr!([s("Well the knights of the round table can't manage it"), s("I can't see how a commoner like you could succeed where we have failed")])).await;
                            } else if opt == 1 {
                                Functions::npcsay(player, n, &arr!([s("I have every right to be proud of myself"), s("My prowess in battle is world renowned")])).await;
                            }
                        }
                    }
                    2 | 3 | 4 | 5 | -1 => {
                        Functions::npcsay(player, n, &arr!([s("Greetings I am Sir Lancelot the greatest knight in the land"), s("What do you want?")])).await;
                        let opt: i32 = Functions::multi_3(player, n, &arr!([s("You're a little full of yourself aren't you?"), s("I seek a quest")])).await;
                        if opt == 0 {
                            Functions::npcsay(player, n, &arr!([s("I have every right to be proud of myself"), s("My prowess in battle is world renowned")])).await;
                        } else if opt == 1 {
                            Functions::npcsay(player, n, &arr!([s("Leave questing to the profesionals"), s("Such as myself")])).await;
                        }
                    }
                    _ => {}
                }
            }
        })
    }
}

class! {
    pub MerlinsCrystalSingleEvent1(MerlinsCrystalSingleEvent1Fields): SingleEvent, "com.openrsc.server.plugins.authentic.quests.members.MerlinsCrystal$1" [] {
        outer: MerlinsCrystal,
        c_n: Npc,
    }
    methods {
        SINGLE_EVENT_ACTION: fn(&Obj) = |this| MerlinsCrystalSingleEvent1::of(this).action();
    }
}

impl MerlinsCrystalSingleEvent1 {
    pub fn new(outer: &MerlinsCrystal, c_n: &Npc, world: &World, owner: &Player, delay: i32, descriptor: &Str, duplication_strategy: DuplicationStrategy) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.f().c_n.set(c_n.clone());
        this.init(world, owner, delay, descriptor, duplication_strategy);
        this
    }
    pub fn init(&self, world: &World, owner: &Player, delay: i32, descriptor: &Str, duplication_strategy: DuplicationStrategy) {
        SingleEvent::init_5(self, world, owner, delay, descriptor, duplication_strategy);
    }
    pub fn action(&self) {
        self.f().c_n.get().remove();
    }
}
