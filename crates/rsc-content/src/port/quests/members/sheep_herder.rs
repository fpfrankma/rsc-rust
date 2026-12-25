// Translated from com.openrsc.server.plugins.authentic.quests.members.SheepHerder by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub SheepHerder(SheepHerderFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.SheepHerder" [QuestInterface, TalkNpcTrigger, OpLocTrigger, UseNpcTrigger, UseLocTrigger] {
    }
    methods {
        QUEST_INTERFACE_GET_QUEST_ID: fn(&Obj) -> i32 = |this| SheepHerder::of(this).get_quest_id();
        QUEST_INTERFACE_GET_QUEST_NAME: fn(&Obj) -> Str = |this| SheepHerder::of(this).get_quest_name();
        QUEST_INTERFACE_GET_QUEST_POINTS: fn(&Obj) -> i32 = |this| SheepHerder::of(this).get_quest_points();
        QUEST_INTERFACE_IS_MEMBERS: fn(&Obj) -> bool = |this| SheepHerder::of(this).is_members();
        QUEST_INTERFACE_HANDLE_REWARD: for<'b> fn(&'b Obj, &'b Player) -> Later<'b, ()> = |this, player| SheepHerder::of(this).handle_reward(player);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| SheepHerder::of(this).block_talk_npc(player, n);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| SheepHerder::of(this).on_talk_npc(player, n);
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| SheepHerder::of(this).block_op_loc(player, obj, command);
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, command| SheepHerder::of(this).on_op_loc(player, obj, command);
        USE_NPC_TRIGGER_BLOCK_USE_NPC: fn(&Obj, &Player, &Npc, &Item) -> bool = |this, player, npc, item| SheepHerder::of(this).block_use_npc(player, npc, item);
        USE_NPC_TRIGGER_ON_USE_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc, &'b Item) -> Later<'b, ()> = |this, player, plague_sheep, item| SheepHerder::of(this).on_use_npc(player, plague_sheep, item);
        USE_LOC_TRIGGER_BLOCK_USE_LOC: fn(&Obj, &Player, &GameObject, &Item) -> bool = |this, player, obj, item| SheepHerder::of(this).block_use_loc(player, obj, item);
        USE_LOC_TRIGGER_ON_USE_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Item) -> Later<'b, ()> = |this, player, obj, item| SheepHerder::of(this).on_use_loc(player, obj, item);
    }
}

impl SheepHerder {
    pub const GATE: i32 = 443;
    pub const CATTLE_FURNACE: i32 = 444;
    #[allow(non_snake_case)]
    pub fn npcEventMap() -> &'static Field<Map<Npc, RestartableDelayedEvent>> {
        static_field!(Map<Npc, RestartableDelayedEvent> = Map::<Npc, RestartableDelayedEvent>::new())
    }
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn get_quest_id(&self) -> i32 {
        return ServerConstantsQuests::SHEEP_HERDER;
    }
    pub fn get_quest_name(&self) -> Str {
        return s("Sheep Herder (members)");
    }
    pub fn get_quest_points(&self) -> i32 {
        return Quest::SHEEP_HERDER().get().reward().get_quest_points();
    }
    pub fn is_members(&self) -> bool {
        return true;
    }
    pub fn handle_reward<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            player.message(&s("well done, you have completed the Plaguesheep quest"));
            let reward: QuestReward = Quest::SHEEP_HERDER().get().reward();
            for xp_reward in reward.get_xp_rewards().each() {
                Functions::inc_stat(player, xp_reward.get_skill().id(), Some(xp_reward.get_base_xp()), Some(xp_reward.get_var_xp()));
            }
            Functions::inc_qp(player, Some(reward.get_quest_points()), true);
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::COUNCILLOR_HALGRIVE.id() || n.get_id() == NpcId::FARMER_BRUMTY.id();
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::FARMER_BRUMTY.id() {
                match player.get_quest_stage_questinterface(&self.up()) {
                    2 => {
                        Functions::say_3(player, n, &arr!([s("hello")])).await;
                        Functions::npcsay(player, n, &arr!([s("hello adventurer"), s("be careful rounding up those sheep"), s("i don't think they've wandered far"), s("but if you touch them you'll become infected as well"), s("there should be a cattle prod in the barn"), s("you can use it to herd up the sheep")])).await;
                    }
                    -1 => {
                        Functions::say_3(player, n, &arr!([s("hello there"), s("i'm sorry about your sheep")])).await;
                        Functions::npcsay(player, n, &arr!([s("that's ok, it had to be done"), s("i just hope none of my other livestock becomes infected")])).await;
                    }
                    _ => {}
                }
            } else if n.get_id() == NpcId::COUNCILLOR_HALGRIVE.id() {
                match player.get_quest_stage_questinterface(&self.up()) {
                    0 => {
                        Functions::say_3(player, n, &arr!([s("how are you?")])).await;
                        Functions::npcsay(player, n, &arr!([s("I've been better")])).await;
                        let menu: i32 = Functions::multi_4(player, n, false, &arr!([s("What's wrong?"), s("That's life for you")])).await;
                        if menu == 0 {
                            Functions::say_3(player, n, &arr!([s("What's wrong?")])).await;
                            Functions::npcsay(player, n, &arr!([s("a plague has spread over west ardounge"), s("apparently it's reasonably contained"), s("but four infected sheep have escaped"), s("they're roaming free in and around east ardounge"), s("the whole city could be infected in days"), s("i need someone to gather the sheep"), s("herd them into a safe enclosure"), s("then kill the sheep"), s("their remains will also need to be disposed of safely in a furnace")])).await;
                            let menu2: i32 = Functions::multi_4(player, n, false, &arr!([s("I can do that for you"), s("That's not a job for me")])).await;
                            if menu2 == 0 {
                                Functions::say_3(player, n, &arr!([s("i can do that for you")])).await;
                                Functions::npcsay(player, n, &arr!([s("good, the enclosure is to the north of the city"), s("On farmer Brumty's farm"), s("the four sheep should still be close to it"), s("before you go into the enclosure"), s("make sure you have protective clothing on"), s("otherwise you'll catch the plague")])).await;
                                Functions::say_3(player, n, &arr!([s("where do I get protective clothing?")])).await;
                                Functions::npcsay(player, n, &arr!([s("Doctor Orbon wears it when trying to save the infected"), s("you'll find him in the chapel"), s("take this poisoned animal feed"), s("give it to the four sheep and they'll peacefully fall asleep")])).await;
                                Functions::mes(&arr!([s("The councillor gives you some sheep poison")]));
                                Functions::delay_1(3).await;
                                Functions::give(player, ItemId::POISONED_ANIMAL_FEED.id(), 1);
                                player.update_quest_stage(self.get_quest_id(), 1);
                            } else if menu2 == 1 {
                                Functions::say_3(player, n, &arr!([s("that's not a job for me")])).await;
                                Functions::npcsay(player, n, &arr!([s("fair enough, it's not nice work")])).await;
                            }
                        } else if menu == 1 {
                            Functions::say_3(player, n, &arr!([s("that's life for you")])).await;
                        }
                    }
                    1 => {
                        Functions::npcsay(player, n, &arr!([s("please find those four sheep as soon as you can"), s("every second counts")])).await;
                        if !player.get_carried_items().has_catalog_id_2(ItemId::POISONED_ANIMAL_FEED.id(), &Optional::<Option<bool>>::empty()) {
                            Functions::say_3(player, n, &arr!([s("Some more sheep poison might be useful")])).await;
                            Functions::mes(&arr!([s("The councillor gives you some more sheep poison")]));
                            Functions::delay_1(3).await;
                            Functions::give(player, ItemId::POISONED_ANIMAL_FEED.id(), 1);
                        }
                    }
                    2 => {
                        Functions::npcsay(player, n, &arr!([s("have you managed to dispose of those four sheep?")])).await;
                        if player.get_cache().has_key(&s("plagueremain1st")) && player.get_cache().has_key(&s("plagueremain2nd")) && player.get_cache().has_key(&s("plagueremain3th")) && player.get_cache().has_key(&s("plagueremain4th")) {
                            Functions::say_3(player, n, &arr!([s("yes i have")])).await;
                            player.get_cache().remove(&s("plague1st"));
                            player.get_cache().remove(&s("plague2nd"));
                            player.get_cache().remove(&s("plague3th"));
                            player.get_cache().remove(&s("plague4th"));
                            player.get_cache().remove(&s("plagueremain1st"));
                            player.get_cache().remove(&s("plagueremain2nd"));
                            player.get_cache().remove(&s("plagueremain3th"));
                            player.get_cache().remove(&s("plagueremain4th"));
                            player.send_quest_complete(ServerConstantsQuests::SHEEP_HERDER).await;
                            Functions::give(player, ItemId::COINS.id(), 3100);
                            Functions::npcsay(player, n, &arr!([s("here take one hundred coins to cover the price of your protective clothing")])).await;
                            Functions::mes(&arr!([s("halgrive gives you 100 coins")]));
                            Functions::delay_1(3).await;
                            Functions::npcsay(player, n, &arr!([s("and another three thousand for your efforts")])).await;
                            Functions::mes(&arr!([s("halgrive gives you another 3000 coins")]));
                            Functions::delay_1(3).await;
                        } else {
                            Functions::say_3(player, n, &arr!([s("erm not quite")])).await;
                            Functions::npcsay(player, n, &arr!([s("not quite's not good enough"), s("all four sheep must be captured, slain and their remains burnt")])).await;
                            Functions::say_3(player, n, &arr!([s("ok i'll get to it")])).await;
                            if !player.get_carried_items().has_catalog_id_2(ItemId::POISONED_ANIMAL_FEED.id(), &Optional::<Option<bool>>::empty()) {
                                Functions::say_3(player, n, &arr!([s("Some more sheep poison might be useful")])).await;
                                player.message(&s("The councillor gives you some more sheep poison"));
                                Functions::give(player, ItemId::POISONED_ANIMAL_FEED.id(), 1);
                            }
                        }
                    }
                    -1 => {
                        Functions::say_3(player, n, &arr!([s("hello again halgrive")])).await;
                        Functions::npcsay(player, n, &arr!([s("well hello again traveller"), s("how are you")])).await;
                        Functions::say_3(player, n, &arr!([s("good thanks and yourself?")])).await;
                        Functions::npcsay(player, n, &arr!([s("much better now i don't have to worry about those sheep")])).await;
                    }
                    _ => {}
                }
            }
        })
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        return obj.get_id() == SheepHerder::GATE;
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == SheepHerder::GATE {
                if self.wearing_protective_clothing(player) || !self.wearing_protective_clothing(player) && player.get_x() == 589 {
                    self.open_gatey(obj, player);
                    if player.get_x() <= 588 {
                        player.teleport_3(589, 541, false);
                    } else {
                        player.teleport_3(588, 540, false);
                    }
                } else {
                    Functions::mes(&arr!([s("this is a restricted area")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("you cannot enter without protective clothing")]));
                    Functions::delay_1(3).await;
                }
            }
        })
    }
    pub fn wearing_protective_clothing(&self, player: &Player) -> bool {
        return player.get_carried_items().get_equipment().has_equipped(ItemId::PROTECTIVE_JACKET.id()) && player.get_carried_items().get_equipment().has_equipped(ItemId::PROTECTIVE_TROUSERS.id());
    }
    pub fn handle_gate_sounds(&self, player: &Player) {
        player.play_sound(&s("opendoor"));
        player.get_world().get_server().get_game_event_handler().add(&SheepHerderSingleTickEvent1::new(self, player, &player.get_world(), player, 5, &s("Sheep Herder Gate Sounds")));
    }
    pub fn open_gatey(&self, object: &GameObject, player: &Player) {
        self.handle_gate_sounds(player);
        player.message(&s("you open the gate and walk through"));
        player.get_world().replace_game_object(object, &GameObject::new_5(&object.get_world(), &object.get_location(), 442, object.get_direction(), object.get_type()));
        player.get_world().delayed_spawn_object(&object.get_loc(), 3000);
    }
    pub fn sheep_yell<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::delay().await;
            player.message(&s("@yel@:Baaaaaaaaa!!!"));
        })
    }
    pub fn block_use_npc(&self, player: &Player, npc: &Npc, item: &Item) -> bool {
        return DataConversions::in_array(&arr!([NpcId::FIRST_PLAGUE_SHEEP.id(), NpcId::SECOND_PLAGUE_SHEEP.id(), NpcId::THIRD_PLAGUE_SHEEP.id(), NpcId::FOURTH_PLAGUE_SHEEP.id()]), npc.get_id());
    }
    pub fn on_use_npc<'a>(&'a self, player: &'a Player, plague_sheep: &'a Npc, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if plague_sheep.get_id() == NpcId::FIRST_PLAGUE_SHEEP.id() || plague_sheep.get_id() == NpcId::SECOND_PLAGUE_SHEEP.id() || plague_sheep.get_id() == NpcId::THIRD_PLAGUE_SHEEP.id() || plague_sheep.get_id() == NpcId::FOURTH_PLAGUE_SHEEP.id() {
                if item.get_catalog_id() == ItemId::CATTLE_PROD.id() {
                    if player.get_carried_items().get_equipment().has_equipped(ItemId::PROTECTIVE_TROUSERS.id()) && player.get_carried_items().get_equipment().has_equipped(ItemId::PROTECTIVE_JACKET.id()) && player.get_quest_stage(self.get_quest_id()) != -1 {
                        if plague_sheep.get_location().in_bounds(589, 543, 592, 548) {
                            player.message(&s("The sheep is already in the pen"));
                            return;
                        }
                        player.message(&s("you nudge the sheep forward"));
                        let mut npc_event: RestartableDelayedEvent = SheepHerder::npcEventMap().get().get(plague_sheep);
                        if npc_event.is_null() {
                            npc_event = SheepHerderRestartableDelayedEvent1::new(self, plague_sheep, &player.get_world(), player, 2 * 640, &s("Sheep Herder Nudge Sheep")).up();
                            SheepHerder::npcEventMap().get().put(plague_sheep, &npc_event);
                            player.get_world().get_server().get_game_event_handler().add(&npc_event);
                        } else {
                            npc_event.reset();
                        }
                        let location: NPCLoc = plague_sheep.get_loc();
                        match NpcId::get_by_id(Some(plague_sheep.get_id())).checked() {
                            NpcId::FIRST_PLAGUE_SHEEP => {
                                if player.get_y() >= 563 {
                                    player.get_world().get_server().get_game_event_handler().add(&SheepHerderGameStateEvent1::new(self, plague_sheep, &location, &player.get_world(), player, 0, &s("Plague Sheep")));
                                } else if player.get_y() >= 559 {
                                    player.get_world().get_server().get_game_event_handler().add(&SheepHerderGameStateEvent2::new(self, plague_sheep, &location, &player.get_world(), player, 0, &s("Plague Sheep")));
                                } else if player.get_y() <= 558 && player.get_y() > 542 {
                                    player.get_world().get_server().get_game_event_handler().add(&SheepHerderGameStateEvent3::new(self, plague_sheep, &location, &player.get_world(), player, 0, &s("Plague Sheep")));
                                } else if player.get_y() < 543 {
                                    self.sheep_yell(player).await;
                                    player.message(&s("the sheep jumps the gate into the enclosure"));
                                    SheepHerder::move_npc(plague_sheep, 590, 546);
                                    return;
                                }
                                player.message(&s("the sheep runs to the north"));
                                self.sheep_yell(player).await;
                            }
                            NpcId::SECOND_PLAGUE_SHEEP => {
                                if player.get_y() >= 559 {
                                    player.get_world().get_server().get_game_event_handler().add(&SheepHerderGameStateEvent4::new(self, plague_sheep, &location, &player.get_world(), player, 0, &s("Plague Sheep")));
                                } else if player.get_y() <= 558 && player.get_y() > 542 {
                                    player.get_world().get_server().get_game_event_handler().add(&SheepHerderGameStateEvent5::new(self, plague_sheep, &location, &player.get_world(), player, 0, &s("Plague Sheep")));
                                } else if player.get_y() < 543 {
                                    self.sheep_yell(player).await;
                                    player.message(&s("the sheep jumps the gate into the enclosure"));
                                    SheepHerder::move_npc(plague_sheep, 590, 546);
                                    return;
                                }
                                player.message(&s("the sheep runs to the north"));
                                self.sheep_yell(player).await;
                            }
                            NpcId::THIRD_PLAGUE_SHEEP => {
                                if plague_sheep.get_x() > 618 {
                                    player.get_world().get_server().get_game_event_handler().add(&SheepHerderGameStateEvent6::new(self, player, plague_sheep, &location, &player.get_world(), player, 0, &s("Plague Sheep")));
                                } else if plague_sheep.get_x() < 619 && plague_sheep.get_x() > 612 {
                                    player.get_world().get_server().get_game_event_handler().add(&SheepHerderGameStateEvent7::new(self, player, plague_sheep, &location, &player.get_world(), player, 0, &s("Plague Sheep")));
                                } else if plague_sheep.get_x() < 613 && plague_sheep.get_x() > 602 {
                                    player.get_world().get_server().get_game_event_handler().add(&SheepHerderGameStateEvent8::new(self, player, plague_sheep, &location, &player.get_world(), player, 0, &s("Plague Sheep")));
                                } else if plague_sheep.get_x() < 603 && plague_sheep.get_x() > 592 {
                                    player.get_world().get_server().get_game_event_handler().add(&SheepHerderGameStateEvent9::new(self, player, plague_sheep, &location, &player.get_world(), player, 0, &s("Plague Sheep")));
                                } else if plague_sheep.get_x() < 593 && plague_sheep.get_x() > 582 {
                                    player.get_world().get_server().get_game_event_handler().add(&SheepHerderGameStateEvent10::new(self, player, plague_sheep, &location, &player.get_world(), player, 0, &s("Plague Sheep")));
                                } else if plague_sheep.get_x() < 586 {
                                    self.sheep_yell(player).await;
                                    player.message(&s("the sheep jumps the gate into the enclosure"));
                                    SheepHerder::move_npc(plague_sheep, 590, 546);
                                    return;
                                }
                                self.sheep_yell(player).await;
                            }
                            NpcId::FOURTH_PLAGUE_SHEEP => {
                                if plague_sheep.get_x() == 603 && plague_sheep.get_y() < 589 {
                                    player.get_world().get_server().get_game_event_handler().add(&SheepHerderGameStateEvent11::new(self, player, plague_sheep, &location, &player.get_world(), player, 0, &s("Plague Sheep")));
                                } else if plague_sheep.get_y() > 589 && plague_sheep.get_y() < 599 {
                                    player.get_world().get_server().get_game_event_handler().add(&SheepHerderGameStateEvent12::new(self, player, plague_sheep, &location, &player.get_world(), player, 0, &s("Plague Sheep")));
                                } else if plague_sheep.get_y() > 598 && plague_sheep.get_y() < 604 {
                                    player.get_world().get_server().get_game_event_handler().add(&SheepHerderGameStateEvent13::new(self, player, plague_sheep, &player.get_world(), player, 0, &s("Plague Sheep")));
                                } else if plague_sheep.get_y() > 583 && plague_sheep.get_y() < 588 {
                                    player.get_world().get_server().get_game_event_handler().add(&SheepHerderGameStateEvent14::new(self, player, plague_sheep, &player.get_world(), player, 0, &s("Plague Sheep")));
                                } else if plague_sheep.get_y() > 575 && plague_sheep.get_y() < 585 {
                                    player.get_world().get_server().get_game_event_handler().add(&SheepHerderGameStateEvent15::new(self, player, plague_sheep, &player.get_world(), player, 0, &s("Plague Sheep")));
                                } else if plague_sheep.get_y() > 567 && plague_sheep.get_y() < 576 {
                                    player.get_world().get_server().get_game_event_handler().add(&SheepHerderGameStateEvent16::new(self, player, plague_sheep, &player.get_world(), player, 0, &s("Plague Sheep")));
                                } else if plague_sheep.get_y() > 565 && plague_sheep.get_y() < 568 {
                                    player.get_world().get_server().get_game_event_handler().add(&SheepHerderGameStateEvent17::new(self, player, plague_sheep, &player.get_world(), player, 0, &s("Plague Sheep")));
                                } else if plague_sheep.get_y() > 551 && plague_sheep.get_y() < 562 {
                                    player.get_world().get_server().get_game_event_handler().add(&SheepHerderGameStateEvent18::new(self, player, plague_sheep, &player.get_world(), player, 0, &s("Plague Sheep")));
                                } else if plague_sheep.get_y() > 547 && plague_sheep.get_y() < 552 {
                                    player.get_world().get_server().get_game_event_handler().add(&SheepHerderGameStateEvent19::new(self, player, plague_sheep, &player.get_world(), player, 0, &s("Plague Sheep")));
                                } else if plague_sheep.get_y() <= 547 {
                                    self.sheep_yell(player).await;
                                    player.message(&s("the sheep jumps the gate into the enclosure"));
                                    SheepHerder::move_npc(plague_sheep, 590, 546);
                                    return;
                                }
                                self.sheep_yell(player).await;
                            }
                            _ => {
                            }
                        }
                    } else {
                        Functions::mes(&arr!([s("this sheep has the plague")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("you better not touch it")]));
                        Functions::delay_1(3).await;
                    }
                } else if item.get_catalog_id() == ItemId::POISONED_ANIMAL_FEED.id() {
                    if plague_sheep.get_location().in_bounds(589, 543, 592, 548) {
                        if plague_sheep.get_id() == NpcId::FIRST_PLAGUE_SHEEP.id() {
                            if player.get_cache().has_key(&s("plagueremain1st")) {
                                Functions::mes(&arr!([s("You have already disposed of this sheep")]));
                                Functions::delay_1(3).await;
                                Functions::mes(&arr!([s("Find a different sheep")]));
                                Functions::delay_1(3).await;
                                return;
                            }
                        } else if plague_sheep.get_id() == NpcId::SECOND_PLAGUE_SHEEP.id() {
                            if player.get_cache().has_key(&s("plagueremain2nd")) {
                                Functions::mes(&arr!([s("You have already disposed of this sheep")]));
                                Functions::delay_1(3).await;
                                Functions::mes(&arr!([s("Find a different sheep")]));
                                Functions::delay_1(3).await;
                                return;
                            }
                        } else if plague_sheep.get_id() == NpcId::THIRD_PLAGUE_SHEEP.id() {
                            if player.get_cache().has_key(&s("plagueremain3th")) {
                                Functions::mes(&arr!([s("You have already disposed of this sheep")]));
                                Functions::delay_1(3).await;
                                Functions::mes(&arr!([s("Find a different sheep")]));
                                Functions::delay_1(3).await;
                                return;
                            }
                        } else if plague_sheep.get_id() == NpcId::FOURTH_PLAGUE_SHEEP.id() {
                            if player.get_cache().has_key(&s("plagueremain4th")) {
                                Functions::mes(&arr!([s("You have already disposed of this sheep")]));
                                Functions::delay_1(3).await;
                                Functions::mes(&arr!([s("Find a different sheep")]));
                                Functions::delay_1(3).await;
                                return;
                            }
                        }
                        Functions::mes(&arr!([s("you give the sheep poisoned sheep feed")]));
                        Functions::delay_1(3).await;
                        player.message(&s("the sheep collapses to the floor and dies"));
                        plague_sheep.killed_by(player);
                    } else {
                        Functions::mes(&arr!([s("you can't kill the sheep out here")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("you might spread the plague")]));
                        Functions::delay_1(3).await;
                    }
                }
            }
        })
    }
    pub fn block_use_loc(&self, player: &Player, obj: &GameObject, item: &Item) -> bool {
        return obj.get_id() == SheepHerder::CATTLE_FURNACE;
    }
    pub fn on_use_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == SheepHerder::CATTLE_FURNACE {
                if DataConversions::in_array(&arr!([ItemId::PLAGUED_SHEEP_REMAINS_1.id(), ItemId::PLAGUED_SHEEP_REMAINS_2.id(), ItemId::PLAGUED_SHEEP_REMAINS_3.id(), ItemId::PLAGUED_SHEEP_REMAINS_4.id()]), item.get_catalog_id()) {
                    if player.get_quest_stage_questinterface(&self.up()) != -1 {
                        if item.get_catalog_id() == ItemId::PLAGUED_SHEEP_REMAINS_1.id() {
                            if !player.get_cache().has_key(&s("plagueremain1st")) {
                                player.get_cache().store(&s("plagueremain1st"), Some(true));
                                player.get_carried_items().remove(&Item::new(ItemId::PLAGUED_SHEEP_REMAINS_1.id()));
                            } else {
                                Functions::mes(&arr!([s("You need to kill this sheep yourself")]));
                                Functions::delay_1(3).await;
                                return;
                            }
                        } else if item.get_catalog_id() == ItemId::PLAGUED_SHEEP_REMAINS_2.id() {
                            if !player.get_cache().has_key(&s("plagueremain2nd")) {
                                player.get_cache().store(&s("plagueremain2nd"), Some(true));
                                player.get_carried_items().remove(&Item::new(ItemId::PLAGUED_SHEEP_REMAINS_2.id()));
                            } else {
                                Functions::mes(&arr!([s("You need to kill this sheep yourself")]));
                                Functions::delay_1(3).await;
                                return;
                            }
                        } else if item.get_catalog_id() == ItemId::PLAGUED_SHEEP_REMAINS_3.id() {
                            if !player.get_cache().has_key(&s("plagueremain3th")) {
                                player.get_cache().store(&s("plagueremain3th"), Some(true));
                                player.get_carried_items().remove(&Item::new(ItemId::PLAGUED_SHEEP_REMAINS_3.id()));
                            } else {
                                Functions::mes(&arr!([s("You need to kill this sheep yourself")]));
                                Functions::delay_1(3).await;
                                return;
                            }
                        } else if item.get_catalog_id() == ItemId::PLAGUED_SHEEP_REMAINS_4.id() {
                            if !player.get_cache().has_key(&s("plagueremain4th")) {
                                player.get_cache().store(&s("plagueremain4th"), Some(true));
                                player.get_carried_items().remove(&Item::new(ItemId::PLAGUED_SHEEP_REMAINS_4.id()));
                            } else {
                                Functions::mes(&arr!([s("You need to kill this sheep yourself")]));
                                Functions::delay_1(3).await;
                                return;
                            }
                        }
                        Functions::mes(&arr!([s("you put the sheep remains in the furnace")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("the remains burn to dust")]));
                        Functions::delay_1(3).await;
                    } else {
                        Functions::mes(&arr!([s("You have already completed this quest")]));
                        Functions::delay_1(3).await;
                    }
                } else {
                    Functions::mes(&arr!([s("Nothing interesting happens")]));
                    Functions::delay_1(3).await;
                }
            }
        })
    }
    pub fn move_npc(n: &Mob, x: i32, y: i32) {
        n.reset_path();
        n.set_location_2(&Point::new(x, y), true);
    }
    pub fn walk_mob(n: &Mob, waypoints: &Array<Point>) {
        n.get_world().get_server().get_game_event_handler().submit(&Runnable::new({ let n = n.clone(); let waypoints = waypoints.clone(); move || {
            n.reset_path();
            let path: Path = Path::new(&n, PathPathType::WALK_TO_POINT);
            for point in waypoints.each() {
                path.add_step(point.get_x(), point.get_y());
            }
            path.finish();
            n.get_walking_queue().set_path(&path);
        } }), &s("Walk Mob"));
    }
}

class! {
    pub SheepHerderSingleTickEvent1(SheepHerderSingleTickEvent1Fields): SingleTickEvent, "com.openrsc.server.plugins.authentic.quests.members.SheepHerder$1" [] {
        outer: SheepHerder,
        c_player: Player,
    }
    methods {
        SINGLE_TICK_EVENT_ACTION: fn(&Obj) = |this| SheepHerderSingleTickEvent1::of(this).action();
    }
}

impl SheepHerderSingleTickEvent1 {
    pub fn new(outer: &SheepHerder, c_player: &Player, world: &World, owner: &Mob, ticks: i32, description: &Str) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.f().c_player.set(c_player.clone());
        this.init(world, owner, ticks, description);
        this
    }
    pub fn init(&self, world: &World, owner: &Mob, ticks: i32, description: &Str) {
        SingleTickEvent::init(self, world, owner, ticks, description);
    }
    pub fn action(&self) {
        self.f().c_player.get().play_sound(&s("opendoor"));
    }
}

class! {
    pub SheepHerderRestartableDelayedEvent1(SheepHerderRestartableDelayedEvent1Fields): RestartableDelayedEvent, "com.openrsc.server.plugins.authentic.quests.members.SheepHerder$2" [] {
        times_ran: i32,
        outer: SheepHerder,
        c_plague_sheep: Npc,
    }
    methods {
        GAME_TICK_EVENT_RUN: fn(&Obj) = |this| SheepHerderRestartableDelayedEvent1::of(this).run();
        RESTARTABLE_DELAYED_EVENT_RESET: fn(&Obj) = |this| SheepHerderRestartableDelayedEvent1::of(this).reset();
    }
}

impl SheepHerderRestartableDelayedEvent1 {
    pub fn new(outer: &SheepHerder, c_plague_sheep: &Npc, world: &World, owner: &Player, delay_ms: i32, descriptor: &Str) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.f().c_plague_sheep.set(c_plague_sheep.clone());
        this.init(world, owner, delay_ms, descriptor);
        this
    }
    pub fn init(&self, world: &World, owner: &Player, delay_ms: i32, descriptor: &Str) {
        RestartableDelayedEvent::init(self, world, owner, delay_ms, descriptor);
        self.f().times_ran.set(0);
    }
    pub fn run(&self) {
        if self.f().times_ran.get() > 60 {
            self.f().c_plague_sheep.get().remove();
            self.stop();
            SheepHerder::npcEventMap().get().remove(&self.f().c_plague_sheep.get());
        }
        self.f().times_ran.add(1);
    }
    pub fn reset(&self) {
        self.f().times_ran.set(0);
    }
}

class! {
    pub SheepHerderGameStateEvent1(SheepHerderGameStateEvent1Fields): GameStateEvent, "com.openrsc.server.plugins.authentic.quests.members.SheepHerder$3" [] {
        outer: SheepHerder,
        c_plague_sheep: Npc,
        c_location: NPCLoc,
    }
    methods {
        GAME_STATE_EVENT_INIT_: fn(&Obj) = |this| SheepHerderGameStateEvent1::of(this).init_();
    }
}

impl SheepHerderGameStateEvent1 {
    pub fn new(outer: &SheepHerder, c_plague_sheep: &Npc, c_location: &NPCLoc, world: &World, owner: &Mob, init_tick_delay: i32, descriptor: &Str) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.f().c_plague_sheep.set(c_plague_sheep.clone());
        this.f().c_location.set(c_location.clone());
        this.init(world, owner, init_tick_delay, descriptor);
        this
    }
    pub fn init(&self, world: &World, owner: &Mob, init_tick_delay: i32, descriptor: &Str) {
        GameStateEvent::init(self, world, owner, init_tick_delay, descriptor);
    }
    pub fn init_(&self) {
        self.add_state(0, &Callable::new({ let this = self.clone(); move || {
            SheepHerder::move_npc(&this.f().c_plague_sheep.get(), 580, 558);
            return this.invoke_next_state(2);
        } }));
        self.add_state(1, &Callable::new({ let this = self.clone(); move || {
            SheepHerder::walk_mob(&this.f().c_plague_sheep.get(), &arr!([Point::new(this.f().c_location.get().start_x(), this.f().c_location.get().start_y())]));
            return null();
        } }));
    }
}

class! {
    pub SheepHerderGameStateEvent2(SheepHerderGameStateEvent2Fields): GameStateEvent, "com.openrsc.server.plugins.authentic.quests.members.SheepHerder$4" [] {
        outer: SheepHerder,
        c_plague_sheep: Npc,
        c_location: NPCLoc,
    }
    methods {
        GAME_STATE_EVENT_INIT_: fn(&Obj) = |this| SheepHerderGameStateEvent2::of(this).init_();
    }
}

impl SheepHerderGameStateEvent2 {
    pub fn new(outer: &SheepHerder, c_plague_sheep: &Npc, c_location: &NPCLoc, world: &World, owner: &Mob, init_tick_delay: i32, descriptor: &Str) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.f().c_plague_sheep.set(c_plague_sheep.clone());
        this.f().c_location.set(c_location.clone());
        this.init(world, owner, init_tick_delay, descriptor);
        this
    }
    pub fn init(&self, world: &World, owner: &Mob, init_tick_delay: i32, descriptor: &Str) {
        GameStateEvent::init(self, world, owner, init_tick_delay, descriptor);
    }
    pub fn init_(&self) {
        self.add_state(0, &Callable::new({ let this = self.clone(); move || {
            SheepHerder::move_npc(&this.f().c_plague_sheep.get(), 585, 553);
            return this.invoke_next_state(2);
        } }));
        self.add_state(1, &Callable::new({ let this = self.clone(); move || {
            SheepHerder::walk_mob(&this.f().c_plague_sheep.get(), &arr!([Point::new(582, 555), Point::new(this.f().c_location.get().start_x(), this.f().c_location.get().start_y())]));
            return null();
        } }));
    }
}

class! {
    pub SheepHerderGameStateEvent3(SheepHerderGameStateEvent3Fields): GameStateEvent, "com.openrsc.server.plugins.authentic.quests.members.SheepHerder$5" [] {
        outer: SheepHerder,
        c_plague_sheep: Npc,
        c_location: NPCLoc,
    }
    methods {
        GAME_STATE_EVENT_INIT_: fn(&Obj) = |this| SheepHerderGameStateEvent3::of(this).init_();
    }
}

impl SheepHerderGameStateEvent3 {
    pub fn new(outer: &SheepHerder, c_plague_sheep: &Npc, c_location: &NPCLoc, world: &World, owner: &Mob, init_tick_delay: i32, descriptor: &Str) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.f().c_plague_sheep.set(c_plague_sheep.clone());
        this.f().c_location.set(c_location.clone());
        this.init(world, owner, init_tick_delay, descriptor);
        this
    }
    pub fn init(&self, world: &World, owner: &Mob, init_tick_delay: i32, descriptor: &Str) {
        GameStateEvent::init(self, world, owner, init_tick_delay, descriptor);
    }
    pub fn init_(&self) {
        self.add_state(0, &Callable::new({ let this = self.clone(); move || {
            SheepHerder::move_npc(&this.f().c_plague_sheep.get(), 594, 538);
            return this.invoke_next_state(2);
        } }));
        self.add_state(1, &Callable::new({ let this = self.clone(); move || {
            SheepHerder::walk_mob(&this.f().c_plague_sheep.get(), &arr!([Point::new(587, 538), Point::new(578, 546), Point::new(this.f().c_location.get().start_x(), this.f().c_location.get().start_y())]));
            return null();
        } }));
    }
}

class! {
    pub SheepHerderGameStateEvent4(SheepHerderGameStateEvent4Fields): GameStateEvent, "com.openrsc.server.plugins.authentic.quests.members.SheepHerder$6" [] {
        outer: SheepHerder,
        c_plague_sheep: Npc,
        c_location: NPCLoc,
    }
    methods {
        GAME_STATE_EVENT_INIT_: fn(&Obj) = |this| SheepHerderGameStateEvent4::of(this).init_();
    }
}

impl SheepHerderGameStateEvent4 {
    pub fn new(outer: &SheepHerder, c_plague_sheep: &Npc, c_location: &NPCLoc, world: &World, owner: &Mob, init_tick_delay: i32, descriptor: &Str) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.f().c_plague_sheep.set(c_plague_sheep.clone());
        this.f().c_location.set(c_location.clone());
        this.init(world, owner, init_tick_delay, descriptor);
        this
    }
    pub fn init(&self, world: &World, owner: &Mob, init_tick_delay: i32, descriptor: &Str) {
        GameStateEvent::init(self, world, owner, init_tick_delay, descriptor);
    }
    pub fn init_(&self) {
        self.add_state(0, &Callable::new({ let this = self.clone(); move || {
            SheepHerder::move_npc(&this.f().c_plague_sheep.get(), 585, 553);
            return this.invoke_next_state(2);
        } }));
        self.add_state(1, &Callable::new({ let this = self.clone(); move || {
            SheepHerder::walk_mob(&this.f().c_plague_sheep.get(), &arr!([Point::new(582, 555), Point::new(this.f().c_location.get().start_x(), this.f().c_location.get().start_y())]));
            return null();
        } }));
    }
}

class! {
    pub SheepHerderGameStateEvent5(SheepHerderGameStateEvent5Fields): GameStateEvent, "com.openrsc.server.plugins.authentic.quests.members.SheepHerder$7" [] {
        outer: SheepHerder,
        c_plague_sheep: Npc,
        c_location: NPCLoc,
    }
    methods {
        GAME_STATE_EVENT_INIT_: fn(&Obj) = |this| SheepHerderGameStateEvent5::of(this).init_();
    }
}

impl SheepHerderGameStateEvent5 {
    pub fn new(outer: &SheepHerder, c_plague_sheep: &Npc, c_location: &NPCLoc, world: &World, owner: &Mob, init_tick_delay: i32, descriptor: &Str) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.f().c_plague_sheep.set(c_plague_sheep.clone());
        this.f().c_location.set(c_location.clone());
        this.init(world, owner, init_tick_delay, descriptor);
        this
    }
    pub fn init(&self, world: &World, owner: &Mob, init_tick_delay: i32, descriptor: &Str) {
        GameStateEvent::init(self, world, owner, init_tick_delay, descriptor);
    }
    pub fn init_(&self) {
        self.add_state(0, &Callable::new({ let this = self.clone(); move || {
            SheepHerder::move_npc(&this.f().c_plague_sheep.get(), 585, 553);
            return this.invoke_next_state(2);
        } }));
        self.add_state(1, &Callable::new({ let this = self.clone(); move || {
            SheepHerder::move_npc(&this.f().c_plague_sheep.get(), 594, 538);
            return this.invoke_next_state(2);
        } }));
        self.add_state(2, &Callable::new({ let this = self.clone(); move || {
            SheepHerder::walk_mob(&this.f().c_plague_sheep.get(), &arr!([Point::new(587, 538), Point::new(581, 542), Point::new(this.f().c_location.get().start_x(), this.f().c_location.get().start_y())]));
            return null();
        } }));
    }
}

class! {
    pub SheepHerderGameStateEvent6(SheepHerderGameStateEvent6Fields): GameStateEvent, "com.openrsc.server.plugins.authentic.quests.members.SheepHerder$8" [] {
        outer: SheepHerder,
        c_player: Player,
        c_plague_sheep: Npc,
        c_location: NPCLoc,
    }
    methods {
        GAME_STATE_EVENT_INIT_: fn(&Obj) = |this| SheepHerderGameStateEvent6::of(this).init_();
    }
}

impl SheepHerderGameStateEvent6 {
    pub fn new(outer: &SheepHerder, c_player: &Player, c_plague_sheep: &Npc, c_location: &NPCLoc, world: &World, owner: &Mob, init_tick_delay: i32, descriptor: &Str) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.f().c_player.set(c_player.clone());
        this.f().c_plague_sheep.set(c_plague_sheep.clone());
        this.f().c_location.set(c_location.clone());
        this.init(world, owner, init_tick_delay, descriptor);
        this
    }
    pub fn init(&self, world: &World, owner: &Mob, init_tick_delay: i32, descriptor: &Str) {
        GameStateEvent::init(self, world, owner, init_tick_delay, descriptor);
    }
    pub fn init_(&self) {
        self.add_state(0, &Callable::new({ let this = self.clone(); move || {
            this.f().c_player.get().message(&s("the sheep runs to the east"));
            SheepHerder::move_npc(&this.f().c_plague_sheep.get(), 614, 531);
            return this.invoke_next_state(2);
        } }));
        self.add_state(1, &Callable::new({ let this = self.clone(); move || {
            SheepHerder::walk_mob(&this.f().c_plague_sheep.get(), &arr!([Point::new(this.f().c_location.get().start_x(), this.f().c_location.get().start_y())]));
            return null();
        } }));
    }
}

class! {
    pub SheepHerderGameStateEvent7(SheepHerderGameStateEvent7Fields): GameStateEvent, "com.openrsc.server.plugins.authentic.quests.members.SheepHerder$9" [] {
        outer: SheepHerder,
        c_player: Player,
        c_plague_sheep: Npc,
        c_location: NPCLoc,
    }
    methods {
        GAME_STATE_EVENT_INIT_: fn(&Obj) = |this| SheepHerderGameStateEvent7::of(this).init_();
    }
}

impl SheepHerderGameStateEvent7 {
    pub fn new(outer: &SheepHerder, c_player: &Player, c_plague_sheep: &Npc, c_location: &NPCLoc, world: &World, owner: &Mob, init_tick_delay: i32, descriptor: &Str) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.f().c_player.set(c_player.clone());
        this.f().c_plague_sheep.set(c_plague_sheep.clone());
        this.f().c_location.set(c_location.clone());
        this.init(world, owner, init_tick_delay, descriptor);
        this
    }
    pub fn init(&self, world: &World, owner: &Mob, init_tick_delay: i32, descriptor: &Str) {
        GameStateEvent::init(self, world, owner, init_tick_delay, descriptor);
    }
    pub fn init_(&self) {
        self.add_state(0, &Callable::new({ let this = self.clone(); move || {
            this.f().c_player.get().message(&s("the sheep runs to the east"));
            SheepHerder::move_npc(&this.f().c_plague_sheep.get(), 604, 531);
            return this.invoke_next_state(2);
        } }));
        self.add_state(1, &Callable::new({ let this = self.clone(); move || {
            SheepHerder::walk_mob(&this.f().c_plague_sheep.get(), &arr!([Point::new(614, 531), Point::new(this.f().c_location.get().start_x(), this.f().c_location.get().start_y())]));
            return null();
        } }));
    }
}

class! {
    pub SheepHerderGameStateEvent8(SheepHerderGameStateEvent8Fields): GameStateEvent, "com.openrsc.server.plugins.authentic.quests.members.SheepHerder$10" [] {
        outer: SheepHerder,
        c_player: Player,
        c_plague_sheep: Npc,
        c_location: NPCLoc,
    }
    methods {
        GAME_STATE_EVENT_INIT_: fn(&Obj) = |this| SheepHerderGameStateEvent8::of(this).init_();
    }
}

impl SheepHerderGameStateEvent8 {
    pub fn new(outer: &SheepHerder, c_player: &Player, c_plague_sheep: &Npc, c_location: &NPCLoc, world: &World, owner: &Mob, init_tick_delay: i32, descriptor: &Str) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.f().c_player.set(c_player.clone());
        this.f().c_plague_sheep.set(c_plague_sheep.clone());
        this.f().c_location.set(c_location.clone());
        this.init(world, owner, init_tick_delay, descriptor);
        this
    }
    pub fn init(&self, world: &World, owner: &Mob, init_tick_delay: i32, descriptor: &Str) {
        GameStateEvent::init(self, world, owner, init_tick_delay, descriptor);
    }
    pub fn init_(&self) {
        self.add_state(0, &Callable::new({ let this = self.clone(); move || {
            this.f().c_player.get().message(&s("the sheep runs to the east"));
            SheepHerder::move_npc(&this.f().c_plague_sheep.get(), 594, 531);
            return this.invoke_next_state(2);
        } }));
        self.add_state(1, &Callable::new({ let this = self.clone(); move || {
            SheepHerder::walk_mob(&this.f().c_plague_sheep.get(), &arr!([Point::new(604, 531), Point::new(614, 531), Point::new(this.f().c_location.get().start_x(), this.f().c_location.get().start_y())]));
            return null();
        } }));
    }
}

class! {
    pub SheepHerderGameStateEvent9(SheepHerderGameStateEvent9Fields): GameStateEvent, "com.openrsc.server.plugins.authentic.quests.members.SheepHerder$11" [] {
        outer: SheepHerder,
        c_player: Player,
        c_plague_sheep: Npc,
        c_location: NPCLoc,
    }
    methods {
        GAME_STATE_EVENT_INIT_: fn(&Obj) = |this| SheepHerderGameStateEvent9::of(this).init_();
    }
}

impl SheepHerderGameStateEvent9 {
    pub fn new(outer: &SheepHerder, c_player: &Player, c_plague_sheep: &Npc, c_location: &NPCLoc, world: &World, owner: &Mob, init_tick_delay: i32, descriptor: &Str) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.f().c_player.set(c_player.clone());
        this.f().c_plague_sheep.set(c_plague_sheep.clone());
        this.f().c_location.set(c_location.clone());
        this.init(world, owner, init_tick_delay, descriptor);
        this
    }
    pub fn init(&self, world: &World, owner: &Mob, init_tick_delay: i32, descriptor: &Str) {
        GameStateEvent::init(self, world, owner, init_tick_delay, descriptor);
    }
    pub fn init_(&self) {
        self.add_state(0, &Callable::new({ let this = self.clone(); move || {
            this.f().c_player.get().message(&s("the sheep runs to the east"));
            SheepHerder::move_npc(&this.f().c_plague_sheep.get(), 584, 531);
            return this.invoke_next_state(2);
        } }));
        self.add_state(1, &Callable::new({ let this = self.clone(); move || {
            SheepHerder::walk_mob(&this.f().c_plague_sheep.get(), &arr!([Point::new(585, 532), Point::new(589, 532), Point::new(594, 531), Point::new(604, 531), Point::new(614, 531), Point::new(this.f().c_location.get().start_x(), this.f().c_location.get().start_y())]));
            return null();
        } }));
    }
}

class! {
    pub SheepHerderGameStateEvent10(SheepHerderGameStateEvent10Fields): GameStateEvent, "com.openrsc.server.plugins.authentic.quests.members.SheepHerder$12" [] {
        outer: SheepHerder,
        c_player: Player,
        c_plague_sheep: Npc,
        c_location: NPCLoc,
    }
    methods {
        GAME_STATE_EVENT_INIT_: fn(&Obj) = |this| SheepHerderGameStateEvent10::of(this).init_();
    }
}

impl SheepHerderGameStateEvent10 {
    pub fn new(outer: &SheepHerder, c_player: &Player, c_plague_sheep: &Npc, c_location: &NPCLoc, world: &World, owner: &Mob, init_tick_delay: i32, descriptor: &Str) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.f().c_player.set(c_player.clone());
        this.f().c_plague_sheep.set(c_plague_sheep.clone());
        this.f().c_location.set(c_location.clone());
        this.init(world, owner, init_tick_delay, descriptor);
        this
    }
    pub fn init(&self, world: &World, owner: &Mob, init_tick_delay: i32, descriptor: &Str) {
        GameStateEvent::init(self, world, owner, init_tick_delay, descriptor);
    }
    pub fn init_(&self) {
        self.add_state(0, &Callable::new({ let this = self.clone(); move || {
            this.f().c_player.get().message(&s("the sheep runs to the southeast"));
            SheepHerder::move_npc(&this.f().c_plague_sheep.get(), 579, 543);
            return this.invoke_next_state(2);
        } }));
        self.add_state(1, &Callable::new({ let this = self.clone(); move || {
            SheepHerder::walk_mob(&this.f().c_plague_sheep.get(), &arr!([Point::new(589, 532), Point::new(594, 531), Point::new(604, 531), Point::new(614, 531), Point::new(this.f().c_location.get().start_x(), this.f().c_location.get().start_y())]));
            return null();
        } }));
    }
}

class! {
    pub SheepHerderGameStateEvent11(SheepHerderGameStateEvent11Fields): GameStateEvent, "com.openrsc.server.plugins.authentic.quests.members.SheepHerder$13" [] {
        outer: SheepHerder,
        c_player: Player,
        c_plague_sheep: Npc,
        c_location: NPCLoc,
    }
    methods {
        GAME_STATE_EVENT_INIT_: fn(&Obj) = |this| SheepHerderGameStateEvent11::of(this).init_();
    }
}

impl SheepHerderGameStateEvent11 {
    pub fn new(outer: &SheepHerder, c_player: &Player, c_plague_sheep: &Npc, c_location: &NPCLoc, world: &World, owner: &Mob, init_tick_delay: i32, descriptor: &Str) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.f().c_player.set(c_player.clone());
        this.f().c_plague_sheep.set(c_plague_sheep.clone());
        this.f().c_location.set(c_location.clone());
        this.init(world, owner, init_tick_delay, descriptor);
        this
    }
    pub fn init(&self, world: &World, owner: &Mob, init_tick_delay: i32, descriptor: &Str) {
        GameStateEvent::init(self, world, owner, init_tick_delay, descriptor);
    }
    pub fn init_(&self) {
        self.add_state(0, &Callable::new({ let this = self.clone(); move || {
            this.f().c_player.get().message(&s("the sheep runs to the south"));
            SheepHerder::move_npc(&this.f().c_plague_sheep.get(), 603, 595);
            return this.invoke_next_state(2);
        } }));
        self.add_state(1, &Callable::new({ let this = self.clone(); move || {
            SheepHerder::walk_mob(&this.f().c_plague_sheep.get(), &arr!([Point::new(this.f().c_location.get().start_x(), this.f().c_location.get().start_y())]));
            return null();
        } }));
    }
}

class! {
    pub SheepHerderGameStateEvent12(SheepHerderGameStateEvent12Fields): GameStateEvent, "com.openrsc.server.plugins.authentic.quests.members.SheepHerder$14" [] {
        outer: SheepHerder,
        c_player: Player,
        c_plague_sheep: Npc,
        c_location: NPCLoc,
    }
    methods {
        GAME_STATE_EVENT_INIT_: fn(&Obj) = |this| SheepHerderGameStateEvent12::of(this).init_();
    }
}

impl SheepHerderGameStateEvent12 {
    pub fn new(outer: &SheepHerder, c_player: &Player, c_plague_sheep: &Npc, c_location: &NPCLoc, world: &World, owner: &Mob, init_tick_delay: i32, descriptor: &Str) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.f().c_player.set(c_player.clone());
        this.f().c_plague_sheep.set(c_plague_sheep.clone());
        this.f().c_location.set(c_location.clone());
        this.init(world, owner, init_tick_delay, descriptor);
        this
    }
    pub fn init(&self, world: &World, owner: &Mob, init_tick_delay: i32, descriptor: &Str) {
        GameStateEvent::init(self, world, owner, init_tick_delay, descriptor);
    }
    pub fn init_(&self) {
        self.add_state(0, &Callable::new({ let this = self.clone(); move || {
            this.f().c_player.get().message(&s("the sheep runs to the southeast"));
            SheepHerder::move_npc(&this.f().c_plague_sheep.get(), 591, 603);
            return this.invoke_next_state(2);
        } }));
        self.add_state(1, &Callable::new({ let this = self.clone(); move || {
            SheepHerder::walk_mob(&this.f().c_plague_sheep.get(), &arr!([Point::new(596, 603), Point::new(598, 599), Point::new(this.f().c_location.get().start_x(), this.f().c_location.get().start_y())]));
            return null();
        } }));
    }
}

class! {
    pub SheepHerderGameStateEvent13(SheepHerderGameStateEvent13Fields): GameStateEvent, "com.openrsc.server.plugins.authentic.quests.members.SheepHerder$15" [] {
        outer: SheepHerder,
        c_player: Player,
        c_plague_sheep: Npc,
    }
    methods {
        GAME_STATE_EVENT_INIT_: fn(&Obj) = |this| SheepHerderGameStateEvent13::of(this).init_();
    }
}

impl SheepHerderGameStateEvent13 {
    pub fn new(outer: &SheepHerder, c_player: &Player, c_plague_sheep: &Npc, world: &World, owner: &Mob, init_tick_delay: i32, descriptor: &Str) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.f().c_player.set(c_player.clone());
        this.f().c_plague_sheep.set(c_plague_sheep.clone());
        this.init(world, owner, init_tick_delay, descriptor);
        this
    }
    pub fn init(&self, world: &World, owner: &Mob, init_tick_delay: i32, descriptor: &Str) {
        GameStateEvent::init(self, world, owner, init_tick_delay, descriptor);
    }
    pub fn init_(&self) {
        self.add_state(0, &Callable::new({ let this = self.clone(); move || {
            this.f().c_player.get().message(&s("the sheep runs over the river to the northeast"));
            SheepHerder::move_npc(&this.f().c_plague_sheep.get(), 587, 596);
            return this.invoke_next_state(2);
        } }));
        self.add_state(1, &Callable::new({ let this = self.clone(); move || {
            SheepHerder::walk_mob(&this.f().c_plague_sheep.get(), &arr!([Point::new(589, 595), Point::new(593, 595), Point::new(595, 587)]));
            return null();
        } }));
    }
}

class! {
    pub SheepHerderGameStateEvent14(SheepHerderGameStateEvent14Fields): GameStateEvent, "com.openrsc.server.plugins.authentic.quests.members.SheepHerder$16" [] {
        outer: SheepHerder,
        c_player: Player,
        c_plague_sheep: Npc,
    }
    methods {
        GAME_STATE_EVENT_INIT_: fn(&Obj) = |this| SheepHerderGameStateEvent14::of(this).init_();
    }
}

impl SheepHerderGameStateEvent14 {
    pub fn new(outer: &SheepHerder, c_player: &Player, c_plague_sheep: &Npc, world: &World, owner: &Mob, init_tick_delay: i32, descriptor: &Str) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.f().c_player.set(c_player.clone());
        this.f().c_plague_sheep.set(c_plague_sheep.clone());
        this.init(world, owner, init_tick_delay, descriptor);
        this
    }
    pub fn init(&self, world: &World, owner: &Mob, init_tick_delay: i32, descriptor: &Str) {
        GameStateEvent::init(self, world, owner, init_tick_delay, descriptor);
    }
    pub fn init_(&self) {
        self.add_state(0, &Callable::new({ let this = self.clone(); move || {
            this.f().c_player.get().message(&s("the sheep runs to the north"));
            SheepHerder::move_npc(&this.f().c_plague_sheep.get(), 588, 578);
            return this.invoke_next_state(2);
        } }));
        self.add_state(1, &Callable::new({ let this = self.clone(); move || {
            SheepHerder::walk_mob(&this.f().c_plague_sheep.get(), &arr!([Point::new(594, 584), Point::new(594, 586)]));
            return null();
        } }));
    }
}

class! {
    pub SheepHerderGameStateEvent15(SheepHerderGameStateEvent15Fields): GameStateEvent, "com.openrsc.server.plugins.authentic.quests.members.SheepHerder$17" [] {
        outer: SheepHerder,
        c_player: Player,
        c_plague_sheep: Npc,
    }
    methods {
        GAME_STATE_EVENT_INIT_: fn(&Obj) = |this| SheepHerderGameStateEvent15::of(this).init_();
    }
}

impl SheepHerderGameStateEvent15 {
    pub fn new(outer: &SheepHerder, c_player: &Player, c_plague_sheep: &Npc, world: &World, owner: &Mob, init_tick_delay: i32, descriptor: &Str) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.f().c_player.set(c_player.clone());
        this.f().c_plague_sheep.set(c_plague_sheep.clone());
        this.init(world, owner, init_tick_delay, descriptor);
        this
    }
    pub fn init(&self, world: &World, owner: &Mob, init_tick_delay: i32, descriptor: &Str) {
        GameStateEvent::init(self, world, owner, init_tick_delay, descriptor);
    }
    pub fn init_(&self) {
        self.add_state(0, &Callable::new({ let this = self.clone(); move || {
            this.f().c_player.get().message(&s("the sheep runs to the north"));
            SheepHerder::move_npc(&this.f().c_plague_sheep.get(), 588, 570);
            return this.invoke_next_state(2);
        } }));
        self.add_state(1, &Callable::new({ let this = self.clone(); move || {
            SheepHerder::walk_mob(&this.f().c_plague_sheep.get(), &arr!([Point::new(594, 578), Point::new(595, 578)]));
            return null();
        } }));
    }
}

class! {
    pub SheepHerderGameStateEvent16(SheepHerderGameStateEvent16Fields): GameStateEvent, "com.openrsc.server.plugins.authentic.quests.members.SheepHerder$18" [] {
        outer: SheepHerder,
        c_player: Player,
        c_plague_sheep: Npc,
    }
    methods {
        GAME_STATE_EVENT_INIT_: fn(&Obj) = |this| SheepHerderGameStateEvent16::of(this).init_();
    }
}

impl SheepHerderGameStateEvent16 {
    pub fn new(outer: &SheepHerder, c_player: &Player, c_plague_sheep: &Npc, world: &World, owner: &Mob, init_tick_delay: i32, descriptor: &Str) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.f().c_player.set(c_player.clone());
        this.f().c_plague_sheep.set(c_plague_sheep.clone());
        this.init(world, owner, init_tick_delay, descriptor);
        this
    }
    pub fn init(&self, world: &World, owner: &Mob, init_tick_delay: i32, descriptor: &Str) {
        GameStateEvent::init(self, world, owner, init_tick_delay, descriptor);
    }
    pub fn init_(&self) {
        self.add_state(0, &Callable::new({ let this = self.clone(); move || {
            this.f().c_player.get().message(&s("the sheep runs to the northeast"));
            SheepHerder::move_npc(&this.f().c_plague_sheep.get(), 589, 562);
            return this.invoke_next_state(2);
        } }));
        self.add_state(1, &Callable::new({ let this = self.clone(); move || {
            SheepHerder::walk_mob(&this.f().c_plague_sheep.get(), &arr!([Point::new(594, 567), Point::new(595, 567)]));
            return null();
        } }));
    }
}

class! {
    pub SheepHerderGameStateEvent17(SheepHerderGameStateEvent17Fields): GameStateEvent, "com.openrsc.server.plugins.authentic.quests.members.SheepHerder$19" [] {
        outer: SheepHerder,
        c_player: Player,
        c_plague_sheep: Npc,
    }
    methods {
        GAME_STATE_EVENT_INIT_: fn(&Obj) = |this| SheepHerderGameStateEvent17::of(this).init_();
    }
}

impl SheepHerderGameStateEvent17 {
    pub fn new(outer: &SheepHerder, c_player: &Player, c_plague_sheep: &Npc, world: &World, owner: &Mob, init_tick_delay: i32, descriptor: &Str) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.f().c_player.set(c_player.clone());
        this.f().c_plague_sheep.set(c_plague_sheep.clone());
        this.init(world, owner, init_tick_delay, descriptor);
        this
    }
    pub fn init(&self, world: &World, owner: &Mob, init_tick_delay: i32, descriptor: &Str) {
        GameStateEvent::init(self, world, owner, init_tick_delay, descriptor);
    }
    pub fn init_(&self) {
        self.add_state(0, &Callable::new({ let this = self.clone(); move || {
            this.f().c_player.get().message(&s("the sheep runs to the northeast"));
            SheepHerder::move_npc(&this.f().c_plague_sheep.get(), 587, 552);
            return this.invoke_next_state(2);
        } }));
        self.add_state(1, &Callable::new({ let this = self.clone(); move || {
            SheepHerder::walk_mob(&this.f().c_plague_sheep.get(), &arr!([Point::new(596, 567)]));
            return null();
        } }));
    }
}

class! {
    pub SheepHerderGameStateEvent18(SheepHerderGameStateEvent18Fields): GameStateEvent, "com.openrsc.server.plugins.authentic.quests.members.SheepHerder$20" [] {
        outer: SheepHerder,
        c_player: Player,
        c_plague_sheep: Npc,
    }
    methods {
        GAME_STATE_EVENT_INIT_: fn(&Obj) = |this| SheepHerderGameStateEvent18::of(this).init_();
    }
}

impl SheepHerderGameStateEvent18 {
    pub fn new(outer: &SheepHerder, c_player: &Player, c_plague_sheep: &Npc, world: &World, owner: &Mob, init_tick_delay: i32, descriptor: &Str) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.f().c_player.set(c_player.clone());
        this.f().c_plague_sheep.set(c_plague_sheep.clone());
        this.init(world, owner, init_tick_delay, descriptor);
        this
    }
    pub fn init(&self, world: &World, owner: &Mob, init_tick_delay: i32, descriptor: &Str) {
        GameStateEvent::init(self, world, owner, init_tick_delay, descriptor);
    }
    pub fn init_(&self) {
        self.add_state(0, &Callable::new({ let this = self.clone(); move || {
            this.f().c_player.get().message(&s("the sheep runs to the northeast"));
            SheepHerder::move_npc(&this.f().c_plague_sheep.get(), 586, 547);
            return this.invoke_next_state(2);
        } }));
        self.add_state(1, &Callable::new({ let this = self.clone(); move || {
            SheepHerder::walk_mob(&this.f().c_plague_sheep.get(), &arr!([Point::new(598, 557)]));
            return null();
        } }));
    }
}

class! {
    pub SheepHerderGameStateEvent19(SheepHerderGameStateEvent19Fields): GameStateEvent, "com.openrsc.server.plugins.authentic.quests.members.SheepHerder$21" [] {
        outer: SheepHerder,
        c_player: Player,
        c_plague_sheep: Npc,
    }
    methods {
        GAME_STATE_EVENT_INIT_: fn(&Obj) = |this| SheepHerderGameStateEvent19::of(this).init_();
    }
}

impl SheepHerderGameStateEvent19 {
    pub fn new(outer: &SheepHerder, c_player: &Player, c_plague_sheep: &Npc, world: &World, owner: &Mob, init_tick_delay: i32, descriptor: &Str) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.f().c_player.set(c_player.clone());
        this.f().c_plague_sheep.set(c_plague_sheep.clone());
        this.init(world, owner, init_tick_delay, descriptor);
        this
    }
    pub fn init(&self, world: &World, owner: &Mob, init_tick_delay: i32, descriptor: &Str) {
        GameStateEvent::init(self, world, owner, init_tick_delay, descriptor);
    }
    pub fn init_(&self) {
        self.add_state(0, &Callable::new({ let this = self.clone(); move || {
            this.f().c_player.get().message(&s("the sheep runs to the northeast"));
            SheepHerder::move_npc(&this.f().c_plague_sheep.get(), 586, 539);
            return this.invoke_next_state(2);
        } }));
        self.add_state(1, &Callable::new({ let this = self.clone(); move || {
            SheepHerder::walk_mob(&this.f().c_plague_sheep.get(), &arr!([Point::new(588, 549)]));
            return null();
        } }));
    }
}
