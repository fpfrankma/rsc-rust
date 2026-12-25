// Translated from com.openrsc.server.plugins.authentic.defaults.DoorAction by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub DoorAction(DoorActionFields): Obj, "com.openrsc.server.plugins.authentic.defaults.DoorAction" [] {
    }
    methods {
    }
}

impl DoorAction {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_wall_object_action(&self, obj: &GameObject, click: Option<i32>, player: &Player) -> bool {
        if EntityDef::f(&obj.get_door_def()).name.get().to_lower_case().contains(&s("door")) || EntityDef::f(&obj.get_door_def()).name.get().equals_ignore_case(&s("door")) || EntityDef::f(&obj.get_door_def()).name.get().equals_ignore_case(&s("odd looking wall")) || EntityDef::f(&obj.get_door_def()).name.get().equals_ignore_case(&s("doorframe")) {
            return true;
        }
        if obj.get_id() == BoundaryId::DOOR_CONTINUE_START_GUIDE.id() && obj.get_x() == 222 && obj.get_y() == 743 {
            return true;
        } else if obj.get_id() == BoundaryId::DOOR_CONTINUE_CONTROLS_GUIDE.id() && obj.get_x() == 224 && obj.get_y() == 737 {
            return true;
        } else if obj.get_id() == BoundaryId::DOOR_CONTINUE_COMBAT_INSTRUCTOR.id() && obj.get_x() == 220 && obj.get_y() == 727 {
            return true;
        } else if obj.get_id() == BoundaryId::DOOR_CONTINUE_COOKING_INSTRUCTOR.id() && obj.get_x() == 212 && obj.get_y() == 729 {
            return true;
        } else if obj.get_id() == BoundaryId::DOOR_CONTINUE_FINANCIAL_ADVISOR.id() && obj.get_x() == 206 && obj.get_y() == 730 {
            return true;
        } else if obj.get_id() == BoundaryId::DOOR_CONTINUE_FISHING_INSTRUCTOR.id() && obj.get_x() == 201 && obj.get_y() == 734 {
            return true;
        } else if obj.get_id() == BoundaryId::DOOR_CONTINUE_MINING_INSTRUCTOR.id() && obj.get_x() == 198 && obj.get_y() == 746 {
            return true;
        } else if obj.get_id() == BoundaryId::DOOR_CONTINUE_BANK_ASSISTANT.id() && obj.get_x() == 204 && obj.get_y() == 752 {
            return true;
        } else if obj.get_id() == BoundaryId::DOOR_CONTINUE_QUEST_ADVISOR.id() && obj.get_x() == 209 && obj.get_y() == 754 {
            return true;
        } else if obj.get_id() == BoundaryId::DOOR_CONTINUE_WILDERNESS_GUIDE.id() && obj.get_x() == 217 && obj.get_y() == 760 {
            return true;
        } else if obj.get_id() == BoundaryId::DOOR_CONTINUE_MAGIC_INSTRUCTOR.id() && obj.get_x() == 222 && obj.get_y() == 760 {
            return true;
        } else if obj.get_id() == BoundaryId::DOOR_CONTINUE_FATIGUE_EXPERT.id() && obj.get_x() == 226 && obj.get_y() == 760 {
            return true;
        } else if obj.get_id() == BoundaryId::DOOR_CONTINUE_COMMUNITY_INSTRUCTOR.id() && obj.get_x() == 230 && obj.get_y() == 759 {
            return true;
        }
        return false;
    }
    pub fn on_wall_object_action<'a>(&'a self, obj: &'a GameObject, click: Option<i32>, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            if self.block_inv_use_on_wall_object(obj, &null(), player) {
                player.message(&s("The door is locked"));
                return;
            }
            if obj.get_id() == BoundaryId::DOOR_CONTINUE_START_GUIDE.id() && obj.get_x() == 222 && obj.get_y() == 743 {
                if player.get_cache().has_key(&s("tutorial")) && player.get_cache().get_int(&s("tutorial")) >= 10 {
                    Functions::do_door(obj, player);
                } else {
                    player.message(&s("You should speak to a guide before going through this door"));
                }
            } else if obj.get_id() == BoundaryId::DOOR_CONTINUE_CONTROLS_GUIDE.id() && obj.get_x() == 224 && obj.get_y() == 737 {
                if player.get_cache().has_key(&s("tutorial")) && player.get_cache().get_int(&s("tutorial")) >= 15 {
                    Functions::do_door(obj, player);
                } else {
                    player.message(&s("Speak to the controls guide before going through this door"));
                }
            } else if obj.get_id() == BoundaryId::DOOR_CONTINUE_COMBAT_INSTRUCTOR.id() && obj.get_x() == 220 && obj.get_y() == 727 {
                if player.get_cache().has_key(&s("tutorial")) && player.get_cache().get_int(&s("tutorial")) >= 25 {
                    Functions::do_door(obj, player);
                } else {
                    player.message(&s("Speak to the combat instructor before going through this door"));
                }
            } else if obj.get_id() == BoundaryId::DOOR_CONTINUE_COOKING_INSTRUCTOR.id() && obj.get_x() == 212 && obj.get_y() == 729 {
                if player.get_cache().has_key(&s("tutorial")) && player.get_cache().get_int(&s("tutorial")) >= 35 {
                    Functions::do_door(obj, player);
                } else {
                    player.message(&s("You should speak to a cooking instructor before going through this door"));
                }
            } else if obj.get_id() == BoundaryId::DOOR_CONTINUE_FINANCIAL_ADVISOR.id() && obj.get_x() == 206 && obj.get_y() == 730 {
                if player.get_cache().has_key(&s("tutorial")) && player.get_cache().get_int(&s("tutorial")) >= 40 {
                    Functions::do_door(obj, player);
                } else {
                    player.message(&s("You should speak to a finance advisor before going through this door"));
                }
            } else if obj.get_id() == BoundaryId::DOOR_CONTINUE_FISHING_INSTRUCTOR.id() && obj.get_x() == 201 && obj.get_y() == 734 {
                if player.get_cache().has_key(&s("tutorial")) && player.get_cache().get_int(&s("tutorial")) >= 45 {
                    Functions::do_door(obj, player);
                } else {
                    player.message(&s("You should speak to the fishing instructor before going through this door"));
                }
            } else if obj.get_id() == BoundaryId::DOOR_CONTINUE_MINING_INSTRUCTOR.id() && obj.get_x() == 198 && obj.get_y() == 746 {
                if player.get_cache().has_key(&s("tutorial")) && player.get_cache().get_int(&s("tutorial")) >= 55 {
                    Functions::do_door(obj, player);
                } else {
                    player.message(&s("You should speak to the mining instructor before going through this door"));
                }
            } else if obj.get_id() == BoundaryId::DOOR_CONTINUE_BANK_ASSISTANT.id() && obj.get_x() == 204 && obj.get_y() == 752 {
                if player.get_cache().has_key(&s("tutorial")) && player.get_cache().get_int(&s("tutorial")) >= 60 {
                    Functions::do_door(obj, player);
                } else {
                    player.message(&s("You should speak to a bank assistant before going through this door"));
                }
            } else if obj.get_id() == BoundaryId::DOOR_CONTINUE_QUEST_ADVISOR.id() && obj.get_x() == 209 && obj.get_y() == 754 {
                if player.get_cache().has_key(&s("tutorial")) && player.get_cache().get_int(&s("tutorial")) >= 65 {
                    Functions::do_door(obj, player);
                } else {
                    player.message(&s("You should speak to the quest advisor before going through this door"));
                }
            } else if obj.get_id() == BoundaryId::DOOR_CONTINUE_WILDERNESS_GUIDE.id() && obj.get_x() == 217 && obj.get_y() == 760 {
                if player.get_cache().has_key(&s("tutorial")) && player.get_cache().get_int(&s("tutorial")) >= 70 {
                    Functions::do_door(obj, player);
                } else {
                    player.message(&s("You should speak to the wilderness guide before going through this door"));
                }
            } else if obj.get_id() == BoundaryId::DOOR_CONTINUE_MAGIC_INSTRUCTOR.id() && obj.get_x() == 222 && obj.get_y() == 760 {
                if player.get_cache().has_key(&s("tutorial")) && player.get_cache().get_int(&s("tutorial")) >= 80 {
                    Functions::do_door(obj, player);
                } else {
                    player.message(&s("You should speak to a magic instructor before going through this door"));
                }
            } else if obj.get_id() == BoundaryId::DOOR_CONTINUE_FATIGUE_EXPERT.id() && obj.get_x() == 226 && obj.get_y() == 760 {
                if player.get_cache().has_key(&s("tutorial")) && player.get_cache().get_int(&s("tutorial")) >= 90 {
                    Functions::do_door(obj, player);
                } else {
                    player.message(&s("You should speak to a fatigue expert before going through this door"));
                }
            } else if obj.get_id() == BoundaryId::DOOR_CONTINUE_COMMUNITY_INSTRUCTOR.id() && obj.get_x() == 230 && obj.get_y() == 759 {
                if player.get_cache().has_key(&s("tutorial")) && player.get_cache().get_int(&s("tutorial")) >= 100 {
                    Functions::do_door(obj, player);
                } else {
                    player.message(&s("You should speak to the community instructor before going through this door"));
                }
            }
            'cases1: {
                match BoundaryId::get_by_id(Some(obj.get_id())).checked() {
                    BoundaryId::DOOR_MELZAR_BASEMENT_FROM_OUTSIDE_OR_EXIT => {
                        if player.get_x() == obj.get_x() - 1 {
                            Functions::do_door(obj, player);
                        } else {
                            player.message(&s("this door is locked"));
                        }
                    }
                    BoundaryId::DOOR_EXIT_GRAND_TREE => {
                        Functions::mes(&arr!([s("you open the door")]));
                        Functions::delay_1(3).await;
                        player.teleport(703, 455);
                        player.message(&s("and walk through"));
                    }
                    BoundaryId::DOOR_ENTER_GRAND_TREE => {
                        Functions::mes(&arr!([s("you open the door")]));
                        Functions::delay_1(3).await;
                        player.teleport(416, 165);
                        player.message(&s("and walk through"));
                    }
                    BoundaryId::DOOR_SHIPYARD_FOREMAN => {
                        if player.get_quest_stage(ServerConstantsQuests::GRAND_TREE) >= 8 {
                            if player.get_x() >= 407 {
                                Functions::do_door(obj, player);
                                player.message(&s("you open the door"));
                                player.message(&s("and walk through"));
                            } else {
                                player.message(&s("the door is locked"));
                            }
                        }
                    }
                    BoundaryId::DOOR_HEROS_GUILD => {
                        if player.get_quest_stage(ServerConstantsQuests::HEROS_QUEST) == -1 {
                            Functions::do_door(obj, player);
                        } else {
                            let achetties: Npc = Functions::ifnearvisnpc(player, NpcId::ACHETTIES.id(), 10);
                            match player.get_quest_stage(ServerConstantsQuests::HEROS_QUEST) {
                                0 => {
                                    achetties.initialize_talk_script(player);
                                }
                                1 | 2 => {
                                    Functions::npcsay(player, &achetties, &arr!([s("Greetings welcome to the hero's guild"), s("How goes thy quest?")])).await;
                                    if player.get_carried_items().has_catalog_id_2(ItemId::RED_FIREBIRD_FEATHER.id(), &Optional::of(&Some(false))) && player.get_carried_items().has_catalog_id_2(ItemId::MASTER_THIEF_ARMBAND.id(), &Optional::of(&Some(false))) && player.get_carried_items().has_catalog_id_2(ItemId::LAVA_EEL.id(), &Optional::of(&Some(false))) {
                                        Functions::say_3(player, &achetties, &arr!([s("I have all the things needed")])).await;
                                        player.send_quest_complete(ServerConstantsQuests::HEROS_QUEST).await;
                                    } else {
                                        Functions::say_3(player, &achetties, &arr!([s("It's tough, I've not done it yet")])).await;
                                        Functions::npcsay(player, &achetties, &arr!([s("Remember you need the feather of an Entrana firebird"), s("A master thief armband"), s("And a cooked lava eel")])).await;
                                        let opt2: i32 = Functions::multi_4(player, &achetties, false, &arr!([s("Any hints on getting the armband?"), s("Any hints on getting the feather?"), s("Any hints on getting the eel?"), s("I'll start looking for all those things then")])).await;
                                        if opt2 == 0 {
                                            Functions::say_3(player, &achetties, &arr!([s("Any hints on getting the thieves armband?")])).await;
                                            Functions::npcsay(player, &achetties, &arr!([s("I'm sure you have relevant contacts to find out about that")])).await;
                                        } else if opt2 == 1 {
                                            Functions::say_3(player, &achetties, &arr!([s("Any hints on getting the feather?")])).await;
                                            Functions::npcsay(player, &achetties, &arr!([s("Not really - Entrana firebirds live on Entrana")])).await;
                                        } else if opt2 == 2 {
                                            Functions::say_3(player, &achetties, &arr!([s("Any hints on getting the eel?")])).await;
                                            Functions::npcsay(player, &achetties, &arr!([s("Maybe go and find someone who knows a lot about fishing?")])).await;
                                        } else if opt2 == 3 {
                                            Functions::say_3(player, &achetties, &arr!([s("I'll start looking for all those things then")])).await;
                                        }
                                    }
                                }
                                _ => {}
                            }
                        }
                    }
                    BoundaryId::DOOR_PHOENIX_WEAPON_KEY => {
                        self.replace_game_object(obj, player, BoundaryId::DOORFRAME.id(), true);
                    }
                    BoundaryId::DOORFRAME => {
                        self.replace_game_object(obj, player, BoundaryId::DOOR.id(), false);
                    }
                    BoundaryId::DOOR => {
                        self.replace_game_object(obj, player, BoundaryId::DOORFRAME.id(), true);
                    }
                    BoundaryId::JAIL_DOOR_SHANTAY_PASS => {
                        if !player.get_cache().has_key(&s("shantay_jail")) {
                            player.message(&s("The door opens."));
                            player.message(&s(""));
                            Functions::do_door(obj, player);
                        } else {
                            player.message(&s("This door is locked."));
                            if player.get_x() >= 66 {
                                let shantay: Npc = Functions::ifnearvisnpc(player, NpcId::SHANTAY.id(), 8);
                                if !shantay.is_null() {
                                    player.message(&s("Shantay saunters over to talk with you."));
                                    Functions::npcsay(player, &shantay, &arr!([s("If you want to be let out, you have to pay a fine of five gold."), s("Do you want to pay now?")])).await;
                                    let pay: i32 = Functions::multi_3(player, &shantay, &arr!([s("Yes, Ok."), s("No thanks, you're not having my money.")])).await;
                                    if pay == 0 {
                                        Functions::npcsay(player, &shantay, &arr!([s("Good, I see that you have come to your senses.")])).await;
                                        if player.get_carried_items().get_inventory().count_id(ItemId::COINS.id()) >= 5 {
                                            Functions::mes(&arr!([s("You hand over five gold pieces to Shantay.")]));
                                            Functions::delay_1(3).await;
                                            Functions::npcsay(player, &shantay, &arr!([s("Great Effendi, now please try to keep the peace.")])).await;
                                            Functions::mes(&arr!([s("Shantay unlocks the door to the cell.")]));
                                            Functions::delay_1(3).await;
                                            player.get_carried_items().remove(&Item::new_int_int(ItemId::COINS.id(), 5));
                                            player.get_cache().remove(&s("shantay_jail"));
                                        } else {
                                            Functions::npcsay(player, &shantay, &arr!([s("You don't have that kind of cash on you I see."), s("But perhaps you have some in your bank?"), s("You can transfer some money from your bank and pay the fine."), s("or you will be sent to a maximum security prison in Port Sarim."), s("Which is it going to be?")])).await;
                                            let menu8: i32 = Functions::multi_4(player, &shantay, false, &arr!([s("I'll pay the fine."), s("I'm not paying the fine!")])).await;
                                            if menu8 == 0 {
                                                Functions::say_3(player, &shantay, &arr!([s("I'll pay the fine.")])).await;
                                                Functions::npcsay(player, &shantay, &arr!([s("Ok then..., you'll need access to your bank.")])).await;
                                                player.set_accessing_bank(true);
                                                ActionSender::show_bank(player);
                                                player.get_cache().remove(&s("shantay_jail"));
                                            } else if menu8 == 1 {
                                                Functions::say_3(player, &shantay, &arr!([s("No thanks, you're not having my money.")])).await;
                                                self.send_to_port_sarim(player, &shantay, 1).await;
                                            }
                                        }
                                    } else if pay == 1 {
                                        Functions::npcsay(player, &shantay, &arr!([s("You have a choice."), s("You can either pay five gold pieces or..."), s("You can be transported to a maximum security prison in Port Sarim."), s("Will you pay the five gold pieces?")])).await;
                                        let menu7: i32 = Functions::multi_3(player, &shantay, &arr!([s("Yes, Ok."), s("No, do your worst!")])).await;
                                        if menu7 == 0 {
                                            Functions::npcsay(player, &shantay, &arr!([s("Good, I see that you have come to your senses.")])).await;
                                            if player.get_carried_items().get_inventory().count_id(ItemId::COINS.id()) >= 5 {
                                                Functions::mes(&arr!([s("You hand over five gold pieces to Shantay.")]));
                                                Functions::delay_1(3).await;
                                                Functions::npcsay(player, &shantay, &arr!([s("Great Effendi, now please try to keep the peace.")])).await;
                                                Functions::mes(&arr!([s("Shantay unlocks the door to the cell.")]));
                                                Functions::delay_1(3).await;
                                                player.get_carried_items().remove(&Item::new_int_int(ItemId::COINS.id(), 5));
                                                player.get_cache().remove(&s("shantay_jail"));
                                            } else {
                                                Functions::npcsay(player, &shantay, &arr!([s("You don't have that kind of cash on you I see."), s("But perhaps you have some in your bank?"), s("You can transfer some money from your bank and pay the fine."), s("or you will be sent to a maximum security prison in Port Sarim."), s("Which is it going to be?")])).await;
                                                let menu8: i32 = Functions::multi_4(player, &shantay, false, &arr!([s("I'll pay the fine."), s("I'm not paying the fine!")])).await;
                                                if menu8 == 0 {
                                                    Functions::say_3(player, &shantay, &arr!([s("I'll pay the fine.")])).await;
                                                    Functions::npcsay(player, &shantay, &arr!([s("Ok then..., you'll need access to your bank.")])).await;
                                                    player.set_accessing_bank(true);
                                                    ActionSender::show_bank(player);
                                                    player.get_cache().remove(&s("shantay_jail"));
                                                } else if menu8 == 1 {
                                                    Functions::say_3(player, &shantay, &arr!([s("No thanks, you're not having my money.")])).await;
                                                    self.send_to_port_sarim(player, &shantay, 1).await;
                                                }
                                            }
                                        } else if menu7 == 1 {
                                            self.send_to_port_sarim(player, &shantay, 0).await;
                                        }
                                    }
                                }
                            }
                        }
                    }
                    BoundaryId::DOOR_LUCIEN_HIDEOUT => {
                        if player.get_quest_stage(ServerConstantsQuests::TEMPLE_OF_IKOV) >= 1 || player.get_quest_stage(ServerConstantsQuests::TEMPLE_OF_IKOV) == -1 || player.get_quest_stage(ServerConstantsQuests::TEMPLE_OF_IKOV) == -2 {
                            player.message(&s("You go through the door"));
                            Functions::do_door(obj, player);
                        } else {
                            Functions::mes(&arr!([s("The door doesn't open")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("No one seems to be in")]));
                            Functions::delay_1(3).await;
                        }
                    }
                    BoundaryId::DOOR_TEMPLE_IKOV_FIRE_WARRIOR => {
                        if player.get_cache().has_key(&s("killedLesarkus")) || player.get_quest_stage(ServerConstantsQuests::TEMPLE_OF_IKOV) == -1 || player.get_quest_stage(ServerConstantsQuests::TEMPLE_OF_IKOV) == -2 {
                            player.message(&s("You go through the door"));
                            Functions::do_door(obj, player);
                        } else {
                            Functions::mes(&arr!([s("The fire warrior's eyes glow")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("The fire warrior glares at the door")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("The door handle is too hot to handle")]));
                            Functions::delay_1(3).await;
                        }
                    }
                    BoundaryId::DOOR_TEMPLE_IKOV_LEVER_PULL => {
                        if player.get_cache().has_key(&s("completeLever")) || player.get_quest_stage(ServerConstantsQuests::TEMPLE_OF_IKOV) == -1 || player.get_quest_stage(ServerConstantsQuests::TEMPLE_OF_IKOV) == -2 {
                            player.message(&s("You go through the door"));
                            Functions::do_door(obj, player);
                        } else {
                            player.message(&s("The door won't open"));
                        }
                    }
                    BoundaryId::DOOR_TEMPLE_IKOV_ICE_ARROW => {
                        if player.get_cache().has_key(&s("openSpiderDoor")) || player.get_x() >= 536 || player.get_quest_stage(ServerConstantsQuests::TEMPLE_OF_IKOV) == -1 || player.get_quest_stage(ServerConstantsQuests::TEMPLE_OF_IKOV) == -2 {
                            player.message(&s("You go through the door"));
                            Functions::do_door(obj, player);
                        } else {
                            player.message(&s("The door won't open"));
                        }
                    }
                    BoundaryId::DOOR_TEMPLE_IKOV_FEAR_ROOM => {
                        if player.get_carried_items().get_equipment().has_equipped(ItemId::PENDANT_OF_LUCIEN.id()) || player.get_y() >= 3335 && player.get_y() <= 3341 {
                            player.message(&s("You go through the door"));
                            Functions::do_door(obj, player);
                        } else {
                            Functions::mes(&arr!([s("As you reach to open the door")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("A great terror comes over you")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("You decide you'll not open this door today")]));
                            Functions::delay_1(3).await;
                        }
                    }
                    BoundaryId::DOOR_TEMPLE_IKOV_LEVER_PIECE => {
                        if player.get_carried_items().get_equipment().has_equipped(ItemId::BOOTS_OF_LIGHTFOOTEDNESS.id()) || player.get_x() >= 546 {
                            player.message(&s("You go through the door"));
                            Functions::do_door(obj, player);
                        } else {
                            player.message(&s("Your weight is too much for the bridge to hold"));
                            player.teleport(544, 3330);
                            Functions::delay().await;
                            player.message(&s("You fall through the bridge"));
                            Functions::delay_1(2).await;
                            player.message(&s("The lava singes you"));
                            player.damage(DataConversions::round_up((player.get_skills().get_level(Skill::HITS().get().id().unwrap()) / 5) as f64));
                        }
                    }
                    BoundaryId::DOORFRAME_GRAY_BRICKS => {
                        self.replace_game_object(obj, player, BoundaryId::DOOR_GRAY_BRICKS.id(), false);
                    }
                    BoundaryId::DOOR_GRAY_BRICKS => {
                        self.replace_game_object(obj, player, BoundaryId::DOORFRAME_GRAY_BRICKS.id(), true);
                    }
                    BoundaryId::DOOR_PICK_LOCK | BoundaryId::DOOR_BRASS_KEY => {
                        player.message(&s("The door is locked"));
                    }
                    BoundaryId::DOOR_KHAZARD_HOUSE => {
                        let mut stop: bool = false;
                        let mut guard: Npc = null();
                        if player.get_carried_items().get_equipment().has_equipped(ItemId::KHAZARD_HELMET.id()) && player.get_carried_items().get_equipment().has_equipped(ItemId::KHAZARD_CHAINMAIL.id()) {
                            Functions::do_door(obj, player);
                        } else if obj.get_x() == 603 && player.get_x() < obj.get_x() {
                            guard = Functions::ifnearvisnpc(player, NpcId::GUARD_KHAZARD_BYPRISONER.id(), 8);
                            stop = true;
                        } else if obj.get_y() == 699 && player.get_y() < obj.get_y() {
                            guard = Functions::ifnearvisnpc(player, NpcId::GUARD_KHAZARD_BRIBABLE.id(), 8);
                            stop = true;
                        } else {
                            Functions::do_door(obj, player);
                        }
                        if stop && !guard.is_null() {
                            if player.get_quest_stage(ServerConstantsQuests::FIGHT_ARENA) == 0 {
                                Functions::npcsay(player, &guard, &arr!([s("you there! halt!"), s("this is General Khazard's private lodgings"), s("what's your business here?")])).await;
                                Functions::say_3(player, &guard, &arr!([s("I'm looking for the 'Servil' prisoners")])).await;
                                Functions::npcsay(player, &guard, &arr!([s("wait until tomorrow, then you can"), s("see them butchered in the arena haha"), s("Now OUT and don't come back!")])).await;
                            } else {
                                Functions::npcsay(player, &guard, &arr!([s("you there! halt!"), s("this is General Khazard's private lodgings"), s("now leave and don't return!")])).await;
                            }
                        }
                    }
                    BoundaryId::DOOR_KHAZARD_BFIELD_LOBBY => {
                        if player.get_cache().has_key(&s("freed_servil")) || player.get_quest_stage(ServerConstantsQuests::FIGHT_ARENA) == -1 || player.get_quest_stage(ServerConstantsQuests::FIGHT_ARENA) == 3 {
                            Functions::do_door(obj, player);
                            return;
                        }
                        let guard_arena_entrance: Npc = Functions::ifnearvisnpc(player, NpcId::GUARD_KHAZARD_ARENA_ENTRANCE.id(), 8);
                        if !guard_arena_entrance.is_null() {
                            Functions::npcsay(player, &guard_arena_entrance, &arr!([s("and where do you think you're going?"), s("only General Khazard decides who fights in the arena"), s("so get out of here")])).await;
                        }
                    }
                    BoundaryId::DOOR_PLAGUE_UNOPENABLE => {
                        if player.get_x() > 624 {
                            let mourner: Npc = Functions::ifnearvisnpc(player, NpcId::MOURNER_WESTARDOUGNE.id(), 8);
                            player.message(&s("The door won't open"));
                            player.message(&s("You notice a black cross on the door"));
                            if !mourner.is_null() {
                                Functions::npcsay(player, &mourner, &arr!([s("I'd stand away from there"), s("That black cross means that house has been touched by the plague")])).await;
                            }
                        }
                    }
                    BoundaryId::DOOR_REHNISON_FAMILY => {
                        if player.get_quest_stage(ServerConstantsQuests::PLAGUE_CITY) >= 6 || player.get_quest_stage(ServerConstantsQuests::PLAGUE_CITY) == -1 {
                            if player.get_y() >= 569 {
                                Functions::do_door(obj, player);
                                player.message(&s("You go through the door"));
                            } else {
                                Functions::do_door(obj, player);
                                player.message(&s("You go through the door"));
                            }
                            return;
                        }
                        let ted: Npc = Functions::ifnearvisnpc(player, NpcId::TED_REHNISON.id(), 8);
                        if !ted.is_null() {
                            player.message(&s("The door won't open"));
                            Functions::npcsay(player, &ted, &arr!([s("Go away we don't want any")])).await;
                            if player.get_y() >= 569 {
                                if player.get_carried_items().remove(&Item::new(ItemId::PLAGUE_CITY_BOOK.id())) != -1 {
                                    Functions::say_3(player, &ted, &arr!([s("I have come to return a book from Jethick")])).await;
                                    Functions::npcsay(player, &ted, &arr!([s("Ok I guess you can come in then")])).await;
                                    Functions::do_door(obj, player);
                                    player.update_quest_stage(ServerConstantsQuests::PLAGUE_CITY, 6);
                                }
                            }
                        }
                    }
                    BoundaryId::DOOR_INFECTED_CAPTURED_ELENA => {
                        let mourner: Npc = Functions::ifnearvisnpc(player, NpcId::MOURNER_WESTARDOUGNE.id(), 8);
                        if player.get_quest_stage(ServerConstantsQuests::PLAGUE_CITY) == 11 || player.get_quest_stage(ServerConstantsQuests::PLAGUE_CITY) == -1 {
                            Functions::do_door(obj, player);
                            return;
                        }
                        if player.get_y() <= 605 || player.get_y() >= 612 {
                            player.message(&s("The door won't open"));
                            player.message(&s("You notice a black cross on the door"));
                            if !mourner.is_null() {
                                Functions::npcsay(player, &mourner, &arr!([s("I'd stand away from there"), s("That black cross means that house has been touched by the plague")])).await;
                                if player.get_carried_items().has_catalog_id_2(ItemId::WARRANT.id(), &Optional::of(&Some(false))) {
                                    Functions::say_3(player, &mourner, &arr!([s("I have a warrant from Bravek to enter here")])).await;
                                    Functions::npcsay(player, &mourner, &arr!([s("this is highly irregular"), s("Please wait while I speak to the head mourner")])).await;
                                    player.message(&s("You wait until the mourner's back is turned and sneak into the building"));
                                    Functions::do_door(obj, player);
                                    return;
                                }
                                if player.get_quest_stage(ServerConstantsQuests::PLAGUE_CITY) == 7 {
                                    let menu: i32 = Functions::multi_4(player, &mourner, false, &arr!([s("but I think a kidnap victim is in here"), s("I fear not a mere plague"), s("thanks for the warning")])).await;
                                    if menu == 0 {
                                        Functions::say_3(player, &mourner, &arr!([s("But I think a kidnap victim is in here")])).await;
                                        Functions::npcsay(player, &mourner, &arr!([s("Sounds unlikely"), s("Even kidnappers wouldn't go in there"), s("even if someone is in there"), s("They're probably dead by now")])).await;
                                        let menu2: i32 = Functions::multi_3(player, &mourner, &arr!([s("Good point"), s("I want to check anyway")])).await;
                                        if menu2 == 0 {
                                        } else if menu2 == 1 {
                                            Functions::npcsay(player, &mourner, &arr!([s("You don't have clearance to go in there")])).await;
                                            Functions::say_3(player, &mourner, &arr!([s("How do I get clearance?")])).await;
                                            Functions::npcsay(player, &mourner, &arr!([s("Well you'd need to apply to the head mourner"), s("Or I suppose Bravek the city warder"), s("I wouldn't get your hopes up though")])).await;
                                            player.update_quest_stage(ServerConstantsQuests::PLAGUE_CITY, 8);
                                        }
                                    } else if menu == 1 {
                                        Functions::say_3(player, &mourner, &arr!([s("I fear not a mere plague")])).await;
                                        Functions::npcsay(player, &mourner, &arr!([s("that's irrelevant"), s("You don't have clearance to go in there")])).await;
                                        Functions::say_3(player, &mourner, &arr!([s("How do I get clearance?")])).await;
                                        Functions::npcsay(player, &mourner, &arr!([s("Well you'd need to apply to the head mourner"), s("Or I suppose Bravek the city warder"), s("I wouldn't get your hopes up though")])).await;
                                        player.update_quest_stage(ServerConstantsQuests::PLAGUE_CITY, 8);
                                    } else if menu == 2 {
                                        Functions::say_3(player, &mourner, &arr!([s("thanks for the warning")])).await;
                                    }
                                }
                            }
                        } else {
                            Functions::do_door(obj, player);
                        }
                    }
                    BoundaryId::DOOR_TO_BRAVEK => {
                        let bravek: Npc = Functions::ifnearvisnpc(player, NpcId::BRAVEK.id(), 8);
                        if player.get_quest_stage(ServerConstantsQuests::PLAGUE_CITY) >= 9 || player.get_quest_stage(ServerConstantsQuests::PLAGUE_CITY) == -1 {
                            Functions::do_door(obj, player);
                            return;
                        }
                        if player.get_x() >= 648 {
                            if !bravek.is_null() {
                                Functions::npcsay(player, &bravek, &arr!([s("Go away,I'm busy"), s("I'm"), s("um"), s("In a meeting")])).await;
                            }
                            player.message(&s("The door won't open"));
                        } else {
                            Functions::do_door(obj, player);
                        }
                    }
                    BoundaryId::DOOR_KHAZARD_BATTLE_FIELD => {
                        Functions::do_door(obj, player);
                    }
                    BoundaryId::DOOR_FISHING_GUILD => {
                        if obj.get_x() != 586 || obj.get_y() != 524 {
                            break 'cases1;
                        }
                        if Functions::get_current_level(player, Skill::FISHING().get().id().unwrap()) < 68 {
                            let master_fisher: Npc = player.get_world().get_npc_5(NpcId::MASTER_FISHER.id(), 582, 588, 524, 527);
                            if !master_fisher.is_null() {
                                Functions::npcsay(player, &master_fisher, &arr!([s("Hello only the top fishers are allowed in here")])).await;
                            }
                            Functions::delay_1(2).await;
                            player.message(&s("You need a fishing level of 68 to enter"));
                        } else {
                            Functions::do_door(obj, player);
                        }
                    }
                    BoundaryId::DOOR_MINING_GUILD => {
                        if obj.get_x() != 268 || obj.get_y() != 3381 {
                            break 'cases1;
                        }
                        if player.get_y() < 3381 {
                            if Functions::get_current_level(player, Skill::MINING().get().id().unwrap()) < 60 {
                                let dwarf: Npc = player.get_world().get_npc_5(NpcId::DWARF_MINING_GUILD.id(), 265, 270, 3379, 3380);
                                if !dwarf.is_null() {
                                    Functions::npcsay(player, &dwarf, &arr!([s("Sorry only the top miners are allowed in there")])).await;
                                }
                                Functions::delay().await;
                                player.message(&s("The door won't open - you need a mining of level 60 to enter"));
                            } else {
                                Functions::do_door(obj, player);
                            }
                        } else {
                            Functions::do_door(obj, player);
                        }
                    }
                    BoundaryId::DOOR_CRAFTING_GUILD => {
                        if obj.get_x() != 347 || obj.get_y() != 601 {
                            return;
                        }
                        if Functions::get_current_level(player, Skill::CRAFTING().get().id().unwrap()) < 40 {
                            let master: Npc = player.get_world().get_npc_5(NpcId::MASTER_CRAFTER.id(), 341, 349, 599, 612);
                            if !master.is_null() {
                                Functions::npcsay(player, &master, &arr!([s("Sorry only experienced craftsmen are allowed in here")])).await;
                            }
                            Functions::delay().await;
                            player.message(&s("You need a crafting level of 40 to enter the guild"));
                        } else if !(player.get_carried_items().get_equipment().has_equipped(ItemId::BROWN_APRON.id()) || player.get_carried_items().get_equipment().has_equipped(ItemId::CRAFTING_CAPE.id())) {
                            let master: Npc = player.get_world().get_npc_5(NpcId::MASTER_CRAFTER.id(), 341, 349, 599, 612);
                            if !master.is_null() {
                                Functions::npcsay(player, &master, &arr!([s("Where's your brown apron?"), s("You can't come in here unless you're wearing a brown apron")])).await;
                            }
                        } else {
                            Functions::do_door(obj, player);
                        }
                    }
                    BoundaryId::DOOR_COOKING_GUILD => {
                        if obj.get_x() != 179 || obj.get_y() != 488 {
                            break 'cases1;
                        }
                        if Functions::get_current_level(player, Skill::COOKING().get().id().unwrap()) < 32 {
                            let chef: Npc = player.get_world().get_npc_5(NpcId::HEAD_CHEF.id(), 176, 181, 480, 487);
                            if !chef.is_null() {
                                Functions::npcsay(player, &chef, &arr!([s("Sorry. Only the finest chefs are allowed in here")])).await;
                            }
                            Functions::delay().await;
                            player.message(&s("You need a cooking level of 32 to enter"));
                        } else if !player.get_carried_items().get_equipment().has_equipped(ItemId::CHEFS_HAT.id()) && !player.get_carried_items().get_equipment().has_equipped(ItemId::COOKING_CAPE.id()) {
                            let chef: Npc = player.get_world().get_npc_5(NpcId::HEAD_CHEF.id(), 176, 181, 480, 487);
                            if !chef.is_null() {
                                Functions::npcsay(player, &chef, &arr!([s("Where's your chef's hat"), s("You can't come in here unless you're wearing a chef's hat")])).await;
                            }
                        } else {
                            Functions::do_door(obj, player);
                        }
                    }
                    BoundaryId::DOOR_WIZARDS_GUILD => {
                        if obj.get_x() != 599 || obj.get_y() != 757 {
                            break 'cases1;
                        }
                        if Functions::get_current_level(player, Skill::MAGIC().get().id().unwrap()) < 66 {
                            let wizard: Npc = player.get_world().get_npc_5(NpcId::HEAD_WIZARD.id(), 596, 597, 755, 758);
                            if !wizard.is_null() {
                                Functions::npcsay(player, &wizard, &arr!([s("You need a magic level of 66 to get in here"), s("The magical energy in here is unsafe for those below that level")])).await;
                            }
                        } else {
                            Functions::do_door(obj, player);
                        }
                    }
                    BoundaryId::ODD_LOOKING_WALL => {
                        player.play_sound(&s("secretdoor"));
                        Functions::do_door_3(obj, player, BoundaryId::NOTHING.id());
                        player.message(&s("You just went through a secret door"));
                    }
                    BoundaryId::DOOR_BLACK_KNIGHT_GUARD_ENTRANCE => {
                        if obj.get_x() != 271 || obj.get_y() != 441 {
                            return;
                        }
                        if player.get_x() <= 270 {
                            if !player.get_carried_items().get_equipment().has_equipped(ItemId::IRON_CHAIN_MAIL_BODY.id()) || !player.get_carried_items().get_equipment().has_equipped(ItemId::MEDIUM_BRONZE_HELMET.id()) {
                                player.message(&s("Only guards are allowed in there!"));
                                return;
                            }
                            Functions::do_door(obj, player);
                        }
                    }
                    BoundaryId::DOOR_DRAYNOR_MANOR_LOBBY => {
                        if obj.get_x() != 210 || obj.get_y() != 553 {
                            return;
                        }
                        if player.get_y() >= 553 {
                            Functions::do_door(obj, player);
                        } else {
                            player.message(&s("The door won't open"));
                        }
                    }
                    BoundaryId::DOOR_DRAYNOR_MANOR_BACK_DOOR => {
                        if obj.get_x() != 199 || obj.get_y() != 551 {
                            return;
                        }
                        Functions::do_door(obj, player);
                        player.message(&s("You go through the door"));
                    }
                    BoundaryId::DOOR_ERNEST_CENTER_MIDDLE_NORTH_OR_LOCKED => {
                        player.message(&s("The door is locked"));
                    }
                    BoundaryId::DOOR_CHAMPIONS_GUILD => {
                        if obj.get_x() != 150 && obj.get_y() != 554 {
                            return;
                        }
                        if player.get_quest_points() < 32 {
                            let champy: Npc = Functions::ifnearvisnpc(player, NpcId::GUILDMASTER.id(), 20);
                            if !champy.is_null() {
                                Functions::npcsay(player, &champy, &arr!([s("You have not proven yourself worthy to enter here yet")])).await;
                                if player.get_quest_points() < 32 {
                                    Functions::mes(&arr!([s("The door won't open - you need at least 32 quest points")]));
                                } else {
                                    Functions::mes(&arr!([s("The door won't open - you need the highest available influence")]));
                                }
                                Functions::delay_1(3).await;
                            }
                            return;
                        }
                        Functions::do_door(obj, player);
                    }
                    BoundaryId::DOOR_LOST_CITY_MARKETPLACE => {
                        if player.get_location().get_x() == 115 || player.get_location().get_y() == 3539 {
                            let n: Npc = player.get_world().get_npc_5(NpcId::DOORMAN.id(), 105, 116, 3536, 3547);
                            if !n.is_null() {
                                Functions::npcsay(player, &n, &arr!([s("You cannot go through this door without paying the trading tax")])).await;
                                Functions::say_3(player, &n, &arr!([s("What do I need to pay?")])).await;
                                Functions::npcsay(player, &n, &arr!([s("One diamond")])).await;
                                let m: i32 = Functions::multi_4(player, &n, false, &arr!([s("Okay"), s("A diamond, are you crazy?"), s("I haven't brought my diamonds with me")])).await;
                                if m == 0 {
                                    Functions::say_3(player, &n, &arr!([s("Okay")])).await;
                                    if !player.get_carried_items().has_catalog_id_2(ItemId::DIAMOND.id(), &Optional::of(&Some(false))) {
                                        Functions::say_3(player, &n, &arr!([s("I haven't brought my diamonds with me")])).await;
                                    } else {
                                        player.message(&s("You give the doorman a diamond"));
                                        player.get_carried_items().remove(&Item::new(ItemId::DIAMOND.id()));
                                        Functions::do_door(obj, player);
                                    }
                                } else if m == 1 {
                                    Functions::say_3(player, &n, &arr!([s("A diamond?"), s("are you crazy?")])).await;
                                    Functions::npcsay(player, &n, &arr!([s("Nope those are the rules")])).await;
                                } else if m == 2 {
                                    Functions::say_3(player, &n, &arr!([s("I haven't brought my diamonds with me")])).await;
                                }
                            }
                            break 'cases1;
                        }
                        if player.get_location().get_x() == 116 || player.get_location().get_y() == 3538 {
                            let n: Npc = player.get_world().get_npc_5(NpcId::DOORMAN.id(), 117, 125, 3531, 3538);
                            if !n.is_null() {
                                Functions::npcsay(player, &n, &arr!([s("You cannot go through this door without paying the trading tax")])).await;
                                Functions::say_3(player, &n, &arr!([s("What do I need to pay?")])).await;
                                Functions::npcsay(player, &n, &arr!([s("One diamond")])).await;
                                let m: i32 = Functions::multi_4(player, &n, false, &arr!([s("Okay"), s("A diamond, are you crazy?"), s("I haven't brought my diamonds with me")])).await;
                                if m == 0 {
                                    Functions::say_3(player, &n, &arr!([s("Okay")])).await;
                                    if !player.get_carried_items().has_catalog_id_2(ItemId::DIAMOND.id(), &Optional::of(&Some(false))) {
                                        Functions::say_3(player, &n, &arr!([s("I haven't brought my diamonds with me")])).await;
                                    } else {
                                        player.message(&s("You give the doorman a diamond"));
                                        player.get_carried_items().remove(&Item::new(ItemId::DIAMOND.id()));
                                        Functions::do_door(obj, player);
                                    }
                                } else if m == 1 {
                                    Functions::say_3(player, &n, &arr!([s("A diamond?"), s("are you crazy?")])).await;
                                    Functions::npcsay(player, &n, &arr!([s("Nope those are the rules")])).await;
                                } else if m == 2 {
                                    Functions::say_3(player, &n, &arr!([s("I haven't brought my diamonds with me")])).await;
                                }
                            }
                        }
                    }
                    BoundaryId::DOOR_TRAINING_OGRES_AND_PRACTICE_ZOMBIES => {
                        Functions::do_door(obj, player);
                    }
                    BoundaryId::DOOR_MOURNER_HEADQUARTERS => {
                        if !player.get_cache().has_key(&s("rotten_apples")) && player.get_quest_stage(ServerConstantsQuests::BIOHAZARD) == 4 {
                            Functions::mes(&arr!([s("the door is locked")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("inside you can hear the mourners eating")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("you need to distract them from their stew")]));
                            Functions::delay_1(3).await;
                        } else if player.get_cache().has_key(&s("rotten_apples")) || player.get_quest_stage(ServerConstantsQuests::BIOHAZARD) == 5 {
                            if player.get_y() <= 572 {
                                Functions::do_door(obj, player);
                                player.player_server_message(MessageType::QUEST, &s("you open the door"));
                                player.player_server_message(MessageType::QUEST, &s("You go through the door"));
                                return;
                            }
                            let door_mourner: Npc = Functions::ifnearvisnpc(player, NpcId::MOURNER_DOOR.id(), 10);
                            if !door_mourner.is_null() {
                                if player.get_carried_items().get_equipment().has_equipped(ItemId::DOCTORS_GOWN.id()) {
                                    Functions::npcsay(player, &door_mourner, &arr!([s("in you go doc")])).await;
                                    Functions::do_door(obj, player);
                                    player.player_server_message(MessageType::QUEST, &s("You go through the door"));
                                } else {
                                    Functions::npcsay(player, &door_mourner, &arr!([s("keep away from there")])).await;
                                    Functions::say_3(player, &door_mourner, &arr!([s("why?")])).await;
                                    Functions::npcsay(player, &door_mourner, &arr!([s("several mourners are ill with food poisoning"), s("we're waiting for a doctor")])).await;
                                }
                            }
                        } else if (player.get_quest_stage(ServerConstantsQuests::BIOHAZARD) > 5 || player.get_quest_stage(ServerConstantsQuests::BIOHAZARD) == -1) && player.get_carried_items().get_equipment().has_equipped(ItemId::DOCTORS_GOWN.id()) {
                            Functions::do_door(obj, player);
                        } else {
                            player.message(&s("the door is locked"));
                        }
                    }
                    BoundaryId::DOOR_SICK_MOURNER => {
                        if player.get_y() >= 1513 {
                            Functions::do_door(obj, player);
                            player.player_server_message(MessageType::QUEST, &s("You go through the door"));
                            return;
                        }
                        if player.get_carried_items().get_equipment().has_equipped(ItemId::DOCTORS_GOWN.id()) {
                            Functions::do_door(obj, player);
                            player.player_server_message(MessageType::QUEST, &s("You go through the door"));
                        } else {
                            player.message(&s("the mourner is refusing to open the door"));
                        }
                    }
                    BoundaryId::DOOR_GUIDOR_ROOM => {
                        if player.get_quest_stage(ServerConstantsQuests::BIOHAZARD) == 7 || player.get_quest_stage(ServerConstantsQuests::BIOHAZARD) == 8 || player.get_quest_stage(ServerConstantsQuests::BIOHAZARD) == 9 || player.get_quest_stage(ServerConstantsQuests::BIOHAZARD) == -1 {
                            if player.get_x() <= 82 {
                                player.player_server_message(MessageType::QUEST, &s("You go through the door"));
                                Functions::do_door(obj, player);
                                return;
                            }
                            if player.get_carried_items().get_equipment().has_equipped(ItemId::PRIEST_ROBE.id()) && player.get_carried_items().get_equipment().has_equipped(ItemId::PRIEST_GOWN.id()) {
                                player.message(&s("guidors wife allows you to go in"));
                                player.player_server_message(MessageType::QUEST, &s("You go through the door"));
                                Functions::do_door(obj, player);
                            } else {
                                player.message(&s("guildors wife refuses to let you enter"));
                            }
                        } else {
                            player.message(&s("the door is locked"));
                        }
                    }
                    _ => {}
                }
            }
        })
    }
    pub fn send_to_port_sarim<'a>(&'a self, player: &'a Player, n: &'a Npc, path: i32) -> Later<'a, ()> {
        Box::pin(async move {
            if path == 0 {
                Functions::npcsay(player, n, &arr!([s("You are to be transported to a maximum security prison in Port Sarim."), s("I hope you've learnt an important lesson from this.")])).await;
            } else if path == 1 {
                Functions::npcsay(player, n, &arr!([s("Very well, I grow tired of you, you'll be taken to a new jail in Port Sarim.")])).await;
            }
            player.teleport_3(281, 665, false);
            player.get_cache().remove(&s("shantay_jail"));
        })
    }
    pub fn block_inv_use_on_wall_object(&self, obj: &GameObject, item: &Item, player: &Player) -> bool {
        if obj.get_id() == BoundaryId::DOOR_DRAYNOR_MANOR_CLOSET_KEY.id() && obj.get_y() == 545 {
            return true;
        }
        if obj.get_id() == BoundaryId::DOOR_SHINY_KEY.id() {
            return true;
        }
        if obj.get_id() >= BoundaryId::DOOR_MELZAR_RED_KEY.id() && obj.get_id() <= BoundaryId::DOOR_MELZAR_MAGENTA_KEY.id() || obj.get_id() == BoundaryId::DOOR_MAZE_KEY.id() {
            return true;
        }
        if obj.get_id() == BoundaryId::DOOR_PHOENIX_WEAPON_KEY.id() {
            return true;
        }
        if obj.get_id() == BoundaryId::DOOR_WITCHS_FRONT_KEY.id() {
            return true;
        }
        if obj.get_id() == BoundaryId::DOOR_BRASS_KEY.id() {
            return true;
        }
        if obj.get_id() == BoundaryId::DOOR_JAIL_KEY.id() && obj.get_x() == 360 && obj.get_y() == 3428 || obj.get_id() == BoundaryId::DOOR_JAIL_KEY.id() && obj.get_x() == 360 && obj.get_y() == 3425 {
            return true;
        }
        if obj.get_id() == BoundaryId::DOOR_DUSTY_KEY.id() && obj.get_x() == 355 && obj.get_y() == 3353 {
            return true;
        }
        return false;
    }
    pub fn on_inv_use_on_wall_object<'a>(&'a self, obj: &'a GameObject, item: &'a Item, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            let mut key_item: i32 = ItemId::NOTHING.id();
            let mut remove: bool = false;
            let mut shows_bubble: bool = false;
            match BoundaryId::get_by_id(Some(obj.get_id())).checked() {
                BoundaryId::DOOR_BRASS_KEY => {
                    key_item = ItemId::BRASS_KEY.id();
                    shows_bubble = true;
                }
                BoundaryId::DOOR_DRAYNOR_MANOR_CLOSET_KEY => {
                    key_item = ItemId::CLOSET_KEY.id();
                    shows_bubble = true;
                }
                BoundaryId::DOOR_WITCHS_FRONT_KEY => {
                    key_item = ItemId::FRONT_DOOR_KEY.id();
                    if player.get_cache().has_key(&s("witch_spawned")) {
                        player.get_cache().remove(&s("witch_spawned"));
                    }
                    shows_bubble = false;
                }
                BoundaryId::DOOR_JAIL_KEY => {
                    key_item = ItemId::JAIL_KEYS.id();
                    shows_bubble = true;
                }
                BoundaryId::DOOR_DUSTY_KEY => {
                    key_item = ItemId::DUSTY_KEY.id();
                    shows_bubble = true;
                }
                BoundaryId::DOOR_MELZAR_RED_KEY => {
                    key_item = ItemId::RED_KEY.id();
                    remove = true;
                    shows_bubble = false;
                }
                BoundaryId::DOOR_MELZAR_ORANGE_KEY => {
                    key_item = ItemId::ORANGE_KEY.id();
                    remove = true;
                    shows_bubble = false;
                }
                BoundaryId::DOOR_MELZAR_YELLOW_KEY => {
                    key_item = ItemId::YELLOW_KEY.id();
                    remove = true;
                    shows_bubble = false;
                }
                BoundaryId::DOOR_MELZAR_BLUE_KEY => {
                    key_item = ItemId::BLUE_KEY.id();
                    remove = true;
                    shows_bubble = false;
                }
                BoundaryId::DOOR_MELZAR_MAGENTA_KEY => {
                    key_item = ItemId::MAGENTA_KEY.id();
                    remove = true;
                    shows_bubble = false;
                }
                BoundaryId::DOOR_MELZAR_BLACK_KEY => {
                    key_item = ItemId::BLACK_KEY.id();
                    remove = true;
                    shows_bubble = false;
                }
                BoundaryId::DOOR_MAZE_KEY => {
                    key_item = ItemId::MAZE_KEY.id();
                    remove = false;
                    shows_bubble = false;
                }
                BoundaryId::DOOR_SHINY_KEY => {
                    key_item = ItemId::SHINY_KEY.id();
                    remove = false;
                    shows_bubble = true;
                }
                _ => {}
            }
            if player.get_carried_items().has_catalog_id(key_item) && item.get_catalog_id() == key_item {
                if key_item == ItemId::FRONT_DOOR_KEY.id() && player.get_quest_stage(ServerConstantsQuests::WITCHS_HOUSE) == 0 {
                    Functions::say_3(player, &null(), &arr!([s("It'd be rude to break into this house")])).await;
                    return;
                }
                if shows_bubble {
                    Functions::thinkbubble(item);
                }
                player.message(&s("you unlock the door"));
                Functions::do_door(obj, player);
                player.message(&s("you go through the door"));
                if remove {
                    player.message(&cat!("Your ", item.get_def(&player.get_world()).get_name().to_lower_case(), " has gone!"));
                    player.get_carried_items().remove(&Item::new(key_item));
                    if obj.get_id() == BoundaryId::DOOR_MELZAR_BLACK_KEY.id() {
                        player.get_cache().store(&s("melzar_unlocked"), Some(true));
                    }
                }
            } else {
                player.message(&s("Nothing interesting happens"));
            }
        })
    }
    pub fn block_object_action(&self, obj: &GameObject, command: &Str, player: &Player) -> bool {
        if obj.get_game_object_def().get_name().to_lower_case().contains(&s("gate")) || obj.get_game_object_def().get_name().to_lower_case().contains(&s("door")) {
            if command.equals_ignore_case(&s("close")) || command.equals_ignore_case(&s("open")) {
                return true;
            }
        }
        return false;
    }
    pub fn on_object_action<'a>(&'a self, obj: &'a GameObject, command: &'a Str, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_game_object_def().get_name().to_lower_case().contains(&s("gate")) {
                self.handle_gates(obj, player).await;
            } else if obj.get_game_object_def().get_name().to_lower_case().contains(&s("door")) {
                self.handle_object_door(obj, player);
            }
        })
    }
    pub fn handle_object_door(&self, obj: &GameObject, player: &Player) {
        if self.block_inv_use_on_wall_object(obj, &null(), player) {
            player.message(&s("the door is locked"));
            return;
        }
        'cases1: {
            match SceneryId::get_by_id(Some(obj.get_id())).checked() {
                SceneryId::BLACK_KNIGHTS_FORTRESS_DOORS => {
                    player.message(&s("the doors are locked"));
                }
                SceneryId::CHEST_GENERIC_CLOSED => {
                    self.replace_game_object_int_boolean_player_gameobject(SceneryId::CHEST_GENERIC_OPEN.id(), true, player, obj);
                }
                SceneryId::CHEST_GENERIC_OPEN => {
                    self.replace_game_object_int_boolean_player_gameobject(SceneryId::CHEST_GENERIC_CLOSED.id(), false, player, obj);
                }
                SceneryId::GATE_METAL_GENERIC_OPEN => {
                    self.replace_game_object_int_boolean_player_gameobject(SceneryId::GATE_METAL_GENERIC_CLOSED.id(), false, player, obj);
                }
                SceneryId::GATE_METAL_GENERIC_CLOSED => {
                    self.replace_game_object_int_boolean_player_gameobject(SceneryId::GATE_METAL_GENERIC_OPEN.id(), true, player, obj);
                }
                SceneryId::DOOR_BANK_OPEN => {
                    self.replace_game_object_int_boolean_player_gameobject(SceneryId::DOOR_BANK_CLOSED.id(), false, player, obj);
                }
                SceneryId::DOOR_BANK_CLOSED => {
                    if obj.get_x() == 467 && obj.get_y() == 518 {
                        player.message(&s("The doors are locked"));
                        break 'cases1;
                    } else if obj.get_x() == 558 && obj.get_y() == 587 {
                        player.message(&s("The doors are locked"));
                        break 'cases1;
                    } else {
                        self.replace_game_object_int_boolean_player_gameobject(SceneryId::DOOR_BANK_OPEN.id(), true, player, obj);
                    }
                }
                SceneryId::MANHOLE_OPEN => {
                    self.replace_game_object_int_boolean_player_gameobject(SceneryId::MANHOLE_CLOSED.id(), false, player, obj);
                }
                SceneryId::MANHOLE_CLOSED => {
                    self.replace_game_object_int_boolean_player_gameobject(SceneryId::MANHOLE_OPEN.id(), true, player, obj);
                }
                SceneryId::COFFIN_DRAYNOR_MANOR_CLOSED => {
                    self.replace_game_object_int_boolean_player_gameobject(SceneryId::COFFIN_DRAYNOR_MANOR_OPEN.id(), true, player, obj);
                }
                SceneryId::COFFIN_DRAYNOR_MANOR_OPEN => {
                    self.replace_game_object_int_boolean_player_gameobject(SceneryId::COFFIN_DRAYNOR_MANOR_CLOSED.id(), false, player, obj);
                }
                _ => {
                    player.message(&s("Nothing interesting happens"));
                }
            }
        }
    }
    pub fn handle_gates<'a>(&'a self, obj: &'a GameObject, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            let mut members: bool = false;
            match SceneryId::get_by_id(Some(obj.get_id())).checked() {
                SceneryId::GATE_WOODEN_GENERIC_CLOSED => {
                    self.replace_game_object_int_boolean_player_gameobject(SceneryId::GATE_WOODEN_GENERIC_OPEN.id(), true, player, obj);
                    return;
                }
                SceneryId::GATE_WOODEN_GENERIC_OPEN => {
                    self.replace_game_object_int_boolean_player_gameobject(SceneryId::GATE_WOODEN_GENERIC_CLOSED.id(), false, player, obj);
                    return;
                }
                SceneryId::GATE_METAL_GENERIC_CLOSED => {
                    self.replace_game_object(obj, player, SceneryId::GATE_METAL_GENERIC_OPEN.id(), true);
                    return;
                }
                SceneryId::GATE_METAL_GENERIC_OPEN => {
                    self.replace_game_object(obj, player, SceneryId::GATE_METAL_GENERIC_CLOSED.id(), false);
                    return;
                }
                SceneryId::GATE_WOODEN_KARAMJA_GLIDER_CLOSED => {
                    if obj.get_x() != 387 || obj.get_y() != 760 {
                        return;
                    }
                    player.message(&s("you open the gate"));
                    Functions::do_gate_3(player, obj, SceneryId::GATE_WOODEN_FISHING_CONTEST_KARAMJA_GLIDER_OPEN.id()).await;
                    Functions::delay_1(2).await;
                    player.message(&s("and walk through"));
                    return;
                }
                SceneryId::GATE_MCGRUBORS_WOOD => {
                    if obj.get_x() != 560 || obj.get_y() != 472 {
                        return;
                    }
                    if player.get_y() <= 472 {
                        player.player_server_message(MessageType::QUEST, &s("the gate is locked"));
                    } else {
                        let forester: Npc = Functions::ifnearvisnpc(player, NpcId::FORESTER.id(), 8);
                        if !forester.is_null() {
                            Functions::npcsay(player, &forester, &arr!([s("Hey you can't come through here"), s("This is private land")])).await;
                            Functions::delay_1(2).await;
                            player.player_server_message(MessageType::QUEST, &s("You will need to find another way in"));
                        } else {
                            player.player_server_message(MessageType::QUEST, &s("You will need to find another way in"));
                            Functions::delay_1(2).await;
                            player.player_server_message(MessageType::QUEST, &s("the gate is locked"));
                        }
                    }
                    return;
                }
                SceneryId::WOODEN_GATE_SHILO_VILLAGE_CLOSED => {
                    if obj.get_x() != 394 || obj.get_y() != 851 {
                        return;
                    }
                    if player.get_x() >= 394 {
                        Functions::mes(&arr!([s("The gate opens smoothly")]));
                        Functions::delay_1(3).await;
                        player.teleport(381, 851);
                        player.message(&s("You make your way out of Shilo Village."));
                    } else {
                        player.message(&s("The gate won't open"));
                    }
                    return;
                }
                SceneryId::METAL_GATE_SHILO_VILLAGE_CLOSED => {
                    if obj.get_x() != 388 || obj.get_y() != 851 {
                        return;
                    }
                    if player.get_quest_stage(ServerConstantsQuests::SHILO_VILLAGE) == -1 {
                        player.teleport(395, 851);
                        player.message(&s("You open the gates and make your way through into"));
                        player.message(&s("the village."));
                        return;
                    }
                    Functions::mes(&arr!([s("The gate feels very cold to your touch!")]));
                    Functions::delay_1(3).await;
                    player.message(&s("Are you sure you want to go through?"));
                    let menu: i32 = Functions::multi(player, &arr!([s("Yes, I am fearless!"), s("No, actually, I have a bad feeling about this!")])).await;
                    if menu == 0 {
                        Functions::changeloc_3(obj, 3000, SceneryId::METAL_GATE_SHILO_VILLAGE_OPEN.id());
                        if player.get_x() >= 388 {
                            Functions::mes(&arr!([s("The gates open very slowly.")]));
                            Functions::delay_1(3).await;
                            player.teleport(387, 852);
                            player.message(&s("You manage to drag your battered body back through the gates."));
                        } else {
                            Functions::mes(&arr!([s("The gates open very slowly...")]));
                            Functions::delay_1(3).await;
                            player.teleport(389, 852);
                            Functions::mes(&arr!([s("As soon as the gates open, the Zombies grab you and start dragging you inside!")]));
                            Functions::delay_1(3).await;
                            player.teleport(391, 852);
                            Functions::say_3(player, &null(), &arr!([s("Oh no, I'm done for!")])).await;
                        }
                    } else if menu == 1 {
                        Functions::mes(&arr!([s("You drag your quivering body  away from the gates.")]));
                        Functions::delay_1(3).await;
                        player.message(&s("You look around, but you don't think anyone saw you."));
                    }
                    return;
                }
                SceneryId::GATE_VARROCK_BIOHAZARD_CLOSED => {
                    if obj.get_x() != 93 || obj.get_y() != 521 {
                        return;
                    }
                    if !Functions::config().f().member_world.get() {
                        player.message(&s("You need to be a member to use this gate"));
                        return;
                    }
                    if player.get_x() >= 94 {
                        if player.get_quest_stage(ServerConstantsQuests::BIOHAZARD) >= 6 && player.get_quest_stage(ServerConstantsQuests::BIOHAZARD) < 8 {
                            let guard: Npc = Functions::ifnearvisnpc(player, NpcId::GUARD_VARROCKGATE.id(), 10);
                            if !guard.is_null() {
                                Functions::npcsay(player, &guard, &arr!([s("Halt. I need to conduct a search on you"), s("There have been reports of a someone bringing a virus into Varrock")])).await;
                            }
                            if player.get_carried_items().has_catalog_id_2(ItemId::ETHENEA.id(), &Optional::of(&Some(false))) {
                                player.get_carried_items().remove(&Item::new(ItemId::ETHENEA.id()));
                                player.message(&s("He takes the vial of ethenea from you"));
                            }
                            if player.get_carried_items().has_catalog_id_2(ItemId::SULPHURIC_BROLINE.id(), &Optional::of(&Some(false))) {
                                player.get_carried_items().remove(&Item::new(ItemId::SULPHURIC_BROLINE.id()));
                                player.message(&s("He takes the vial of sulphuric broline from you"));
                            }
                            if player.get_carried_items().has_catalog_id_2(ItemId::LIQUID_HONEY.id(), &Optional::of(&Some(false))) {
                                player.get_carried_items().remove(&Item::new(ItemId::LIQUID_HONEY.id()));
                                player.message(&s("He takes the vial of liquid honey from you"));
                            }
                        }
                        player.message(&s("you open the gate and pass through"));
                        Functions::do_gate_4(player, obj, SceneryId::GATE_VARROCK_BIOHAZARD_OPEN.id(), &Point::new(92, 522)).await;
                    } else {
                        player.message(&s("you open the gate and pass through"));
                        Functions::do_gate_3(player, obj, SceneryId::GATE_VARROCK_BIOHAZARD_OPEN.id()).await;
                    }
                    return;
                }
                SceneryId::GATE_MEMBERS_RED_DRAGONS_AND_RETRO_PLAYER_HOUSES => {
                    members = true;
                }
                SceneryId::GATE_MEMBERS_TAVERLY_AND_RETRO_ASGARNIA => {
                    members = true;
                }
                SceneryId::GATE_MEMBERS_WILDERNESS_ICE_GIANT => {
                    members = true;
                }
                SceneryId::GATE_MEMBERS_NE_WILDERNESS => {
                    members = true;
                }
                SceneryId::GATE_MEMBERS_CRAFTING_GUILD_RETRO_BANK_VAULT => {
                    members = true;
                }
                SceneryId::GATE_MEMBERS_KARAMJA => {
                    members = true;
                }
                SceneryId::GATE_COMBAT_CAMP => {
                    let lathas_guard: Npc = Functions::ifnearvisnpc(player, NpcId::GUARD_GATE_TRAINING_CAMP.id(), 10);
                    if player.get_quest_stage(ServerConstantsQuests::BIOHAZARD) == -1 {
                        if player.get_y() <= 551 {
                            Functions::do_gate(player, obj).await;
                        } else {
                            if !lathas_guard.is_null() {
                                Functions::npcsay(player, &lathas_guard, &arr!([s("the king has granted you access to this training area"), s("make good use of it, soon all you strength will be needed")])).await;
                            }
                            Functions::do_gate(player, obj).await;
                        }
                        player.message(&s("you open the gate"));
                    } else {
                        Functions::npcsay(player, &lathas_guard, &arr!([s("this is a restricted area"), s("you can only enter under the authority of king lathas")])).await;
                    }
                    return;
                }
                SceneryId::GNOME_STRONGHOLD_GATE => {
                    if player.get_y() <= 531 && player.get_quest_stage(ServerConstantsQuests::GRAND_TREE) == 8 {
                        let mut spawned: bool = false;
                        let mut n: Npc = Functions::ifnearvisnpc(player, NpcId::GNOME_GUARD.id(), 15);
                        if n.is_null() {
                            n = Functions::addnpc_world_int_int_int_int(&player.get_world(), NpcId::GNOME_GUARD.id(), 705, 530, 30000);
                            n.set_busy(true);
                            spawned = true;
                        }
                        Functions::npcsay(player, &n, &arr!([s("halt human")])).await;
                        Functions::say_3(player, &n, &arr!([s("what?, why?")])).await;
                        Functions::npcsay(player, &n, &arr!([s("from order of the head tree guardian..."), s("..you cannot leave")])).await;
                        Functions::say_3(player, &n, &arr!([s("that's crazy, why?")])).await;
                        Functions::npcsay(player, &n, &arr!([s("humans are planning to attack our stronghold"), s("you could be a spy")])).await;
                        Functions::say_3(player, &n, &arr!([s("that's ridiculous")])).await;
                        Functions::npcsay(player, &n, &arr!([s("maybe, but that's the orders, I'm sorry")])).await;
                        Functions::mes(&arr!([s("the gnome refuses to open the gate")]));
                        Functions::delay_1(3).await;
                        if spawned {
                            n.set_busy(false);
                            n.remove();
                        }
                        return;
                    } else if player.get_y() >= 532 && player.get_quest_stage(ServerConstantsQuests::GRAND_TREE) == 10 {
                        let n: Npc = Functions::ifnearvisnpc(player, NpcId::GNOME_GUARD.id(), 15);
                        Functions::npcsay(player, &n, &arr!([s("i'm afraid that we have orders not to let you in")])).await;
                        Functions::say_3(player, &n, &arr!([s("orders from who?")])).await;
                        Functions::npcsay(player, &n, &arr!([s("the head tree guardian, he say's you're a spy")])).await;
                        Functions::say_3(player, &n, &arr!([s("glough!")])).await;
                        Functions::npcsay(player, &n, &arr!([s("i'm sorry but you'll have to leave")])).await;
                        return;
                    }
                    members = true;
                }
                SceneryId::GATE_BANK_VAULT => {
                    members = false;
                    player.player_server_message(MessageType::QUEST, &s("the gate is locked"));
                    return;
                }
                SceneryId::GATE_MEMBERS_EDGEVILLE_DUNGEON => {
                    members = true;
                }
                SceneryId::GATE_MEMBERS_DIGSITE => {
                    members = true;
                }
                SceneryId::GATE_MEMBERS_WILDERNESS_KBD => {
                    members = true;
                }
                SceneryId::GATE_MEMBERS_WILDERNESS_BLACK_DRAGON => {
                    members = true;
                }
                _ => {
                    player.message(&s("Nothing interesting happens"));
                    return;
                }
            }
            if members && !Functions::config().f().member_world.get() {
                player.message(&s("You need to be a member to use this gate"));
                return;
            }
            player.message(&s("you go through the gate"));
            Functions::do_gate(player, obj).await;
        })
    }
    pub fn replace_game_object_int_boolean_player_gameobject(&self, new_id: i32, open: bool, player: &Player, object: &GameObject) {
        player.get_world().replace_game_object(object, &GameObject::new_5(&object.get_world(), &object.get_location(), new_id, object.get_direction(), object.get_type()));
        player.play_sound(&(if open { s("opendoor") } else { s("closedoor") }));
    }
    pub fn replace_game_object(&self, obj: &GameObject, owner: &Player, new_id: i32, open: bool) {
        if open {
            owner.message(&cat!("The ", if obj.get_game_object_def().get_name().equals_ignore_case(&s("gate")) { s("gate") } else { s("door") }, " swings open"));
        } else {
            owner.message(&cat!("The ", if obj.get_game_object_def().get_name().equals_ignore_case(&s("gate")) { s("gate") } else { s("door") }, " creaks shut"));
        }
        owner.play_sound(&(if open { s("opendoor") } else { s("closedoor") }));
        owner.get_world().replace_game_object(obj, &GameObject::new_5(&obj.get_world(), &obj.get_location(), new_id, obj.get_direction(), obj.get_type()));
    }
}
