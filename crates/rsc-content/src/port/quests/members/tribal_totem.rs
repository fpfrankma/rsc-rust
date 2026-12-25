// Translated from com.openrsc.server.plugins.authentic.quests.members.TribalTotem by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub TribalTotem(TribalTotemFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.TribalTotem" [QuestInterface, TalkNpcTrigger, OpLocTrigger, UseLocTrigger, OpBoundTrigger] {
        first_opt: bool,
        second_opt: bool,
        third_opt: bool,
    }
    methods {
        QUEST_INTERFACE_GET_QUEST_ID: fn(&Obj) -> i32 = |this| TribalTotem::of(this).get_quest_id();
        QUEST_INTERFACE_GET_QUEST_NAME: fn(&Obj) -> Str = |this| TribalTotem::of(this).get_quest_name();
        QUEST_INTERFACE_GET_QUEST_POINTS: fn(&Obj) -> i32 = |this| TribalTotem::of(this).get_quest_points();
        QUEST_INTERFACE_IS_MEMBERS: fn(&Obj) -> bool = |this| TribalTotem::of(this).is_members();
        QUEST_INTERFACE_HANDLE_REWARD: for<'b> fn(&'b Obj, &'b Player) -> Later<'b, ()> = |this, player| TribalTotem::of(this).handle_reward(player);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| TribalTotem::of(this).block_talk_npc(player, n);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| TribalTotem::of(this).on_talk_npc(player, n);
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| TribalTotem::of(this).block_op_loc(player, obj, command);
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, command| TribalTotem::of(this).on_op_loc(player, obj, command);
        USE_LOC_TRIGGER_BLOCK_USE_LOC: fn(&Obj, &Player, &GameObject, &Item) -> bool = |this, player, obj, item| TribalTotem::of(this).block_use_loc(player, obj, item);
        USE_LOC_TRIGGER_ON_USE_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Item) -> Later<'b, ()> = |this, player, obj, item| TribalTotem::of(this).on_use_loc(player, obj, item);
        OP_BOUND_TRIGGER_BLOCK_OP_BOUND: fn(&Obj, &Player, &GameObject, Option<i32>) -> bool = |this, player, obj, click| TribalTotem::of(this).block_op_bound(player, obj, click);
        OP_BOUND_TRIGGER_ON_OP_BOUND: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, Option<i32>) -> Later<'b, ()> = |this, player, obj, click| TribalTotem::of(this).on_op_bound(player, obj, click);
    }
}

impl TribalTotem {
    pub const HANDELMORT_CHEST_OPEN: i32 = 332;
    pub const HANDELMORT_CHEST_CLOSED: i32 = 333;
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        self.f().first_opt.set(false);
        self.f().second_opt.set(false);
        self.f().third_opt.set(false);
    }
    pub fn get_quest_id(&self) -> i32 {
        return ServerConstantsQuests::TRIBAL_TOTEM;
    }
    pub fn get_quest_name(&self) -> Str {
        return s("Tribal totem (members)");
    }
    pub fn get_quest_points(&self) -> i32 {
        return Quest::TRIBAL_TOTEM().get().reward().get_quest_points();
    }
    pub fn is_members(&self) -> bool {
        return true;
    }
    pub fn handle_reward<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            player.message(&s("Well done you have completed the tribal totem quest"));
            let reward: QuestReward = Quest::TRIBAL_TOTEM().get().reward();
            for xp_reward in reward.get_xp_rewards().each() {
                Functions::inc_stat(player, xp_reward.get_skill().id(), Some(xp_reward.get_base_xp()), Some(xp_reward.get_var_xp()));
            }
            Functions::inc_qp(player, Some(reward.get_quest_points()), true);
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return DataConversions::in_array(&arr!([NpcId::KANGAI_MAU.id(), NpcId::HORACIO.id(), NpcId::WIZARD_CROMPERTY.id(), NpcId::RPDT_EMPLOYEE.id()]), n.get_id());
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::KANGAI_MAU.id() {
                match player.get_quest_stage_questinterface(&self.up()) {
                    0 => {
                        Functions::npcsay(player, n, &arr!([s("Hello I Kangai Mau"), s("Of the Rantuki tribe")])).await;
                        let opt: i32 = Functions::multi_3(player, n, &arr!([s("And what are you doing in Brimhaven?"), s("I'm in search of adventure"), s("Who are the Rantuki tribe?")])).await;
                        if opt == 0 {
                            Functions::npcsay(player, n, &arr!([s("I looking for someone brave"), s("To go on important mission for me"), s("Someone skilled in thievery and sneaking about"), s("I am told I can find such people in Brimhaven")])).await;
                            let sub_opt: i32 = Functions::multi_3(player, n, &arr!([s("Tell me of this mission"), s("Yep I have heard there are many of that type here")])).await;
                            if sub_opt == 0 {
                                Functions::say_3(player, n, &arr!([s("I may be able to help")])).await;
                                Functions::npcsay(player, n, &arr!([s("I need someone to go on a mission"), s("To the city of Ardougne"), s("There you will need to find the house of Lord Handelmort"), s("In his house he has our tribal totem"), s("We need it back")])).await;
                                let sub_menu: i32 = Functions::multi_4(player, n, false, &arr!([s("Ok I will get it back"), s("Why does he have it?"), s("How can I find Handelmort's house?")])).await;
                                if sub_menu == 0 {
                                    Functions::say_3(player, n, &arr!([s("Ok I will get it back")])).await;
                                    player.update_quest_stage_questinterface_int(&self.up(), 1);
                                } else if sub_menu == 1 {
                                    Functions::say_3(player, n, &arr!([s("Why does he have it?")])).await;
                                    Functions::npcsay(player, n, &arr!([s("Lord Handelmort is an Ardougnese explorer"), s("Which mean he think he allowed to come and steal our stuff"), s("To put in his private museum")])).await;
                                    let sub_opt1: i32 = Functions::multi_4(player, n, false, &arr!([s("Ok I will get it back"), s("How can I find Handlemort's house?")])).await;
                                    if sub_opt1 == 0 {
                                        Functions::say_3(player, n, &arr!([s("Ok I will get it back")])).await;
                                        player.update_quest_stage_questinterface_int(&self.up(), 1);
                                    } else if sub_opt1 == 1 {
                                        Functions::say_3(player, n, &arr!([s("How can I find Handelmort's house"), s("Ardougne is a big place")])).await;
                                        Functions::npcsay(player, n, &arr!([s("I don't know Ardougne")])).await;
                                    }
                                } else if sub_menu == 2 {
                                    Functions::say_3(player, n, &arr!([s("How can I find Handelmort's house"), s("Ardougne is a big place")])).await;
                                    Functions::npcsay(player, n, &arr!([s("I don't know Ardougne")])).await;
                                }
                            }
                        } else if opt == 1 {
                            Functions::npcsay(player, n, &arr!([s("Adventure is something I may be able to give"), s("I need someone to go on a mission"), s("To the city of Ardougne"), s("There you will need to find the house of Lord Handelmort"), s("In his house he has our tribal totem"), s("We need it back")])).await;
                            let sub_opt: i32 = Functions::multi_4(player, n, false, &arr!([s("Ok I will get it back"), s("Why does he have it?"), s("How can I find Handelmort's house?")])).await;
                            if sub_opt == 0 {
                                Functions::say_3(player, n, &arr!([s("Ok I will get it back")])).await;
                                player.update_quest_stage_questinterface_int(&self.up(), 1);
                            } else if sub_opt == 1 {
                                Functions::say_3(player, n, &arr!([s("Why does he have it?")])).await;
                                Functions::npcsay(player, n, &arr!([s("Lord Handelmort is an Ardougnese explorer"), s("Which mean he think he allowed to come and steal our stuff"), s("To put in his private museum")])).await;
                                let sub_opt1: i32 = Functions::multi_4(player, n, false, &arr!([s("Ok I will get it back"), s("How can I find Handelmort's house?")])).await;
                                if sub_opt1 == 0 {
                                    Functions::say_3(player, n, &arr!([s("Ok I will get it back")])).await;
                                    player.update_quest_stage_questinterface_int(&self.up(), 1);
                                } else if sub_opt1 == 1 {
                                    Functions::say_3(player, n, &arr!([s("How can I find Handelmort's house"), s("Ardougne is a big place")])).await;
                                    Functions::npcsay(player, n, &arr!([s("I don't know Ardougne")])).await;
                                }
                            } else if sub_opt == 2 {
                                Functions::say_3(player, n, &arr!([s("How can I find Handelmort's house"), s("Ardougne is a big place")])).await;
                                Functions::npcsay(player, n, &arr!([s("I don't know Ardougne")])).await;
                            }
                        } else if opt == 2 {
                            Functions::npcsay(player, n, &arr!([s("A proud and noble tribe of Karamja"), s("Now we are few"), s("Men come from across sea"), s("And settle on our hunting grounds")])).await;
                        }
                    }
                    1 | 2 => {
                        Functions::npcsay(player, n, &arr!([s("Have you got our totem back?")])).await;
                        if player.get_carried_items().get_inventory().count_id(ItemId::TRIBAL_TOTEM.id()) >= 1 {
                            Functions::say_3(player, n, &arr!([s("Yes I have")])).await;
                            Functions::npcsay(player, n, &arr!([s("Thank you brave adventurer")])).await;
                            player.send_quest_complete(ServerConstantsQuests::TRIBAL_TOTEM).await;
                            Functions::npcsay(player, n, &arr!([s("Here have some freshly cooked Karamja fish"), s("Caught specially by our people")])).await;
                            player.get_carried_items().remove(&Item::new(ItemId::TRIBAL_TOTEM.id()));
                            Functions::give(player, ItemId::SWORDFISH.id(), 5);
                        } else {
                            Functions::say_3(player, n, &arr!([s("No it's not that easy")])).await;
                            Functions::npcsay(player, n, &arr!([s("Bah, you no good")])).await;
                        }
                    }
                    -1 => {
                        Functions::npcsay(player, n, &arr!([s("greetings esteemed thief")])).await;
                    }
                    _ => {}
                }
            } else if n.get_id() == NpcId::HORACIO.id() {
                Functions::npcsay(player, n, &arr!([s("It's a fine day to be out in the garden isn't it?")])).await;
                let menu: i32 = Functions::multi_4(player, n, false, &arr!([s("Yes, it's very nice"), s("So who are you?")])).await;
                if menu == 0 {
                    Functions::say_3(player, n, &arr!([s("Yes, it's very nice")])).await;
                } else if menu == 1 {
                    Functions::say_3(player, n, &arr!([s("So who are you")])).await;
                    Functions::npcsay(player, n, &arr!([s("My name is Horacio Dobson"), s("I am the gardener to Lord Handelmort"), s("All this around you is my handywork")])).await;
                    if player.get_quest_stage_questinterface(&self.up()) != 0 {
                        let sub_menu: i32 = Functions::multi_3(player, n, &arr!([s("So do you garden round the back too?"), s("Do you need any help?")])).await;
                        if sub_menu == 0 {
                            Functions::npcsay(player, n, &arr!([s("That I do")])).await;
                            Functions::say_3(player, n, &arr!([s("Doesn't all this security in this house"), s("get in your way?")])).await;
                            Functions::npcsay(player, n, &arr!([s("Ah, I'm used to all that"), s("I have my keys, the dogs knows me"), s("And I know by heart the combination to the door lock"), s("It's rather easy, it's his middle name")])).await;
                            Functions::say_3(player, n, &arr!([s("Who's middle name?")])).await;
                            Functions::npcsay(player, n, &arr!([s("Hmm I shouldn't have said that"), s("Forget I said it")])).await;
                        } else if sub_menu == 1 {
                            Functions::npcsay(player, n, &arr!([s("Trying to muscle in on my job ehh?"), s("I'm happy to do this all myself")])).await;
                        }
                    }
                }
            } else if n.get_id() == NpcId::WIZARD_CROMPERTY.id() {
                Functions::npcsay(player, n, &arr!([s("Hello there"), s("My name is Cromperty"), s("I am a wizard and an inventor")])).await;
                let menu: i32 = Functions::multi_3(player, n, &arr!([s("Two jobs, thats got to be tough"), s("So what have you invented?")])).await;
                if menu == 0 {
                    Functions::npcsay(player, n, &arr!([s("Not when you combine them it isn't"), s("I invent magic things")])).await;
                    let sub_menu: i32 = Functions::multi_3(player, n, &arr!([s("So what have you invented?"), s("Well I shall leave you to your inventing")])).await;
                    if sub_menu == 0 {
                        self.invented_dialogue(player, n).await;
                    }
                } else if menu == 1 {
                    self.invented_dialogue(player, n).await;
                }
            } else if n.get_id() == NpcId::RPDT_EMPLOYEE.id() {
                Functions::npcsay(player, n, &arr!([s("Welcome to RPDT")])).await;
                if player.get_cache().has_key(&s("label")) && player.get_quest_stage_questinterface(&self.up()) == 1 {
                    let menu: i32 = Functions::multi_3(player, n, &arr!([s("So when are you going to deliver this crate?"), s("Thank you, it's interesting in here")])).await;
                    if menu == 0 {
                        Functions::npcsay(player, n, &arr!([s("I suppose I could do it now")])).await;
                        n.teleport(558, 616);
                        let obj: GameObject = player.get_view_area().get_game_object(&Point::location(558, 617));
                        player.get_world().unregister_game_object(&obj);
                        player.get_world().delayed_spawn_object(&obj.get_loc(), 30000);
                        Functions::mes(&arr!([s("The employee picks up the crate")]));
                        Functions::delay_1(3).await;
                        n.teleport(559, 612);
                        Functions::mes(&arr!([s("And takes it out to be delivered")]));
                        Functions::delay_1(3).await;
                        player.get_cache().remove(&s("label"));
                        player.update_quest_stage_questinterface_int(&self.up(), 2);
                    }
                } else {
                    Functions::say_3(player, n, &arr!([s("Thank you very much")])).await;
                }
            }
        })
    }
    pub fn invented_dialogue<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, n, &arr!([s("My latest inevention is my patent pending teleport block"), s("Stand on this block here"), s("I do a bit of the old hocus pocus"), s("And abracadabra you end up on the other teleport block")])).await;
            let sub_menu1: i32 = Functions::multi_3(player, n, &arr!([s("So where is the other block?"), s("Can I be teleported please?"), s("Well done, that's very clever")])).await;
            if sub_menu1 == 0 {
                Functions::npcsay(player, n, &arr!([s("I would guess somewhere between here and the wizards tower in Misthalin"), s("All I know is it hasn't got there yet"), s("Or the wizards there would have contacted me"), s("I am using the RPDT to deliver it")])).await;
                let menu3: i32 = Functions::multi_3(player, n, &arr!([s("Can I be teleported please?"), s("Who are the RPDT?")])).await;
                if menu3 == 0 {
                    Functions::npcsay(player, n, &arr!([s("By all means"), s("Though I don't know where you will come out"), s("Wherever the other teleport block is I suppose")])).await;
                    let tp: i32 = Functions::multi_4(player, n, false, &arr!([s("Yes, that sounds good teleport me"), s("That sounds dangerous leave me here")])).await;
                    if tp == 0 {
                        Functions::say_3(player, n, &arr!([s("Yes, that sounds good"), s("teleport me")])).await;
                        player.teleport_3(545, 577, false);
                        Functions::mes(&arr!([s("Cromperty takes out a small box")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("Cromperty presses a switch on the box")]));
                        Functions::delay_1(3).await;
                        if player.get_quest_stage_questinterface(&self.up()) == 2 || player.get_quest_stage_questinterface(&self.up()) == -1 {
                            player.teleport_3(560, 588, true);
                        } else {
                            player.teleport_3(558, 617, true);
                        }
                    } else if tp == 1 {
                        Functions::say_3(player, n, &arr!([s("That sounds dangerous leave me here")])).await;
                    }
                } else if menu3 == 1 {
                    Functions::npcsay(player, n, &arr!([s("The runescape parcel delivery team")])).await;
                }
            } else if sub_menu1 == 1 {
                Functions::npcsay(player, n, &arr!([s("By all means"), s("Though I don't know where you will come out"), s("Wherever the other teleport block is I suppose")])).await;
                let tp: i32 = Functions::multi_4(player, n, false, &arr!([s("Yes, that sounds good teleport me"), s("That sounds dangerous leave me here")])).await;
                if tp == 0 {
                    Functions::say_3(player, n, &arr!([s("Yes, that sounds good"), s("teleport me")])).await;
                    player.teleport_3(545, 577, false);
                    Functions::mes(&arr!([s("Cromperty takes out a small box")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("Cromperty presses a switch on the box")]));
                    Functions::delay_1(3).await;
                    if player.get_quest_stage_questinterface(&self.up()) == 2 || player.get_quest_stage_questinterface(&self.up()) == -1 {
                        player.teleport_3(560, 588, true);
                    } else {
                        player.teleport_3(558, 617, true);
                    }
                } else if tp == 1 {
                    Functions::say_3(player, n, &arr!([s("That sounds dangerous leave me here")])).await;
                }
            }
        })
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        return obj.get_id() == 290 && obj.get_x() == 557 && obj.get_y() == 615 || obj.get_id() == 290 && obj.get_x() == 557 && obj.get_y() == 614 || obj.get_id() == 329 && obj.get_x() == 559 && obj.get_y() == 617 || obj.get_id() == 328 && obj.get_x() == 558 && obj.get_y() == 617 || obj.get_id() == 331 && obj.get_x() == 563 && obj.get_y() == 587 || (obj.get_id() == 332 || obj.get_id() == 333) && obj.get_x() == 560 && obj.get_y() == 1531;
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == 290 && obj.get_x() == 557 && obj.get_y() == 615 || obj.get_id() == 290 && obj.get_x() == 557 && obj.get_y() == 614 {
                player.message(&s("The crate is empty"));
            } else if obj.get_id() == 329 && obj.get_x() == 559 && obj.get_y() == 617 {
                Functions::mes(&arr!([s("There is a label on this crate")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("It says")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("to Lord Handelmort")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("Handelmort Mansion")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("Ardougne")]));
                Functions::delay_1(3).await;
                if player.get_carried_items().has_catalog_id_2(ItemId::ADDRESS_LABEL.id(), &Optional::<Option<bool>>::empty()) || player.get_cache().has_key(&s("label")) {
                    Functions::mes(&arr!([s("It doesn't seem possible to open the crate")]));
                    Functions::delay_1(3).await;
                } else {
                    Functions::mes(&arr!([s("You take the label")]));
                    Functions::delay_1(3).await;
                    Functions::give(player, ItemId::ADDRESS_LABEL.id(), 1);
                }
            } else if obj.get_id() == 328 && obj.get_x() == 558 && obj.get_y() == 617 {
                if player.get_cache().has_key(&s("label")) {
                    Functions::mes(&arr!([s("There is a label on this crate")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("It says")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("to Lord Handelmort")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("Handelmort Mansion")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("Ardougne")]));
                    Functions::delay_1(3).await;
                    return;
                }
                Functions::mes(&arr!([s("Its ready to be delivered")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("To the wizard's tower in Misthalin")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("It doesn't seem possible to open the crate")]));
                Functions::delay_1(3).await;
            } else if obj.get_id() == 331 && obj.get_x() == 563 && obj.get_y() == 587 {
                if command.equals_ignore_case(&s("Search for traps")) {
                    if Functions::get_current_level(player, Skill::THIEVING().get().id().unwrap()) < 21 {
                        Functions::mes(&arr!([s("You don't find anything interesting")]));
                        Functions::delay_1(3).await;
                    } else {
                        Functions::mes(&arr!([s("You find a trap in the stairs")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("You make a note of the trap's location")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("Ready for next time you go up the stairs")]));
                        Functions::delay_1(3).await;
                        player.get_cache().store(&s("trapy"), Some(true));
                    }
                } else if command.equals_ignore_case(&s("Go up")) {
                    if player.get_cache().has_key(&s("trapy")) {
                        player.message(&s("You go up the stairs"));
                        player.get_cache().remove(&s("trapy"));
                        player.teleport_3(563, 1534, false);
                    } else {
                        Functions::mes(&arr!([s("You here a click beneath you")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("You feel yourself falling")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("You have fallen through a trap")]));
                        Functions::delay_1(3).await;
                        player.teleport_3(563, 3418, false);
                        player.damage(7);
                    }
                }
            } else if (obj.get_id() == TribalTotem::HANDELMORT_CHEST_OPEN || obj.get_id() == TribalTotem::HANDELMORT_CHEST_CLOSED) && obj.get_x() == 560 && obj.get_y() == 1531 {
                if command.equals_ignore_case(&s("open")) {
                    Functions::open_generic_object(obj, player, TribalTotem::HANDELMORT_CHEST_OPEN, &arr!([s("You open the chest")]));
                } else if command.equals_ignore_case(&s("close")) {
                    Functions::close_generic_object(obj, player, TribalTotem::HANDELMORT_CHEST_CLOSED, &arr!([s("You close the chest")]));
                } else {
                    player.message(&s("You search the chest"));
                    Functions::delay_1(4).await;
                    if player.get_carried_items().has_catalog_id_2(ItemId::TRIBAL_TOTEM.id(), &Optional::<Option<bool>>::empty()) {
                        player.message(&s("The chest is empty"));
                        Functions::delay_1(4).await;
                    } else {
                        player.message(&s("You find a tribal totem which you take"));
                        Functions::delay_1(4).await;
                        Functions::give(player, ItemId::TRIBAL_TOTEM.id(), 1);
                    }
                }
            }
        })
    }
    pub fn block_use_loc(&self, player: &Player, obj: &GameObject, item: &Item) -> bool {
        return obj.get_id() == 328 && item.get_catalog_id() == ItemId::ADDRESS_LABEL.id();
    }
    pub fn on_use_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == 328 && item.get_catalog_id() == ItemId::ADDRESS_LABEL.id() {
                if player.get_quest_stage_questinterface(&self.up()) == -1 {
                    player.message(&s("You've already done this!"));
                } else {
                    player.message(&s("You stick the label on the crate"));
                    Functions::say_3(player, &null(), &arr!([s("Now I just need someone to deliver it for me")])).await;
                    player.get_carried_items().remove(&Item::new(ItemId::ADDRESS_LABEL.id()));
                    player.get_cache().store(&s("label"), Some(true));
                }
            }
        })
    }
    pub fn block_op_bound(&self, player: &Player, obj: &GameObject, click: Option<i32>) -> bool {
        return obj.get_id() == 98 && obj.get_x() == 561 && obj.get_y() == 586;
    }
    pub fn on_op_bound<'a>(&'a self, player: &'a Player, obj: &'a GameObject, click: Option<i32>) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == 98 && obj.get_x() == 561 && obj.get_y() == 586 && click.unwrap() == 0 {
                player.message(&s("choose a position for dial 1"));
                let dial: i32 = Functions::multi(player, &arr!([s("postition A"), s("position B"), s("Position C"), s("Position D")])).await;
                if dial >= 0 || dial <= 3 {
                    if dial == 1 {
                        self.f().first_opt.set(true);
                    }
                    player.message(&s("choose a position for dial 2"));
                    let dial2: i32 = Functions::multi(player, &arr!([s("position R"), s("position S"), s("position T"), s("Position U")])).await;
                    if dial2 >= 0 || dial2 <= 3 {
                        if dial2 == 0 {
                            self.f().second_opt.set(true);
                        }
                        player.message(&s("choose a position for dial 3"));
                        let dial3: i32 = Functions::multi(player, &arr!([s("postition A"), s("position B"), s("Position C"), s("Position D")])).await;
                        if dial3 >= 0 || dial3 <= 3 {
                            if dial3 == 0 {
                                self.f().third_opt.set(true);
                            }
                            player.message(&s("choose a position for dial 4"));
                            let dial4: i32 = Functions::multi(player, &arr!([s("postition A"), s("position B"), s("Position C"), s("Position D")])).await;
                            if dial4 >= 0 || dial4 <= 3 {
                                if self.f().first_opt.get() && self.f().second_opt.get() && self.f().third_opt.get() && dial4 == 3 {
                                    player.message(&s("You here a satisfying click"));
                                    player.message(&s("You go through the door"));
                                    Functions::do_door(obj, player);
                                } else {
                                    player.message(&s("The door fails to open"));
                                }
                            }
                        }
                    }
                }
            }
        })
    }
}
