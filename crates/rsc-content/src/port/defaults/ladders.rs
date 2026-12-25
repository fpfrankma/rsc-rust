// Translated from com.openrsc.server.plugins.authentic.defaults.Ladders by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Ladders(LaddersFields): Obj, "com.openrsc.server.plugins.authentic.defaults.Ladders" [] {
    }
    methods {
    }
}

impl Ladders {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_object_action(&self, obj: &GameObject, command: &Str, player: &Player) -> bool {
        return command.equals(&s("climb-down")) || command.equals(&s("go down")) || command.equals(&s("climb down")) || command.equals(&s("climb-up")) || command.equals(&s("go up")) || command.equals(&s("pull"));
    }
    pub fn on_object_action<'a>(&'a self, obj: &'a GameObject, command: &'a Str, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == 487 && !Functions::config().f().member_world.get() {
                player.message(&player.f().member_message.get());
                return;
            } else if obj.get_id() == 79 && obj.get_x() == 243 && obj.get_y() == 95 {
                player.message(&s("Are you sure you want to go down to this lair?"));
                let menu: i32 = Functions::multi(player, &arr!([s("Yes I take the risk!"), s("No stay up here.")])).await;
                if menu == 0 {
                    player.message(&s("You climb down the manhole and land in a water lair"));
                    player.teleport(98, 2931);
                } else if menu == 1 {
                    player.message(&s("You decide to stay."));
                }
                return;
            } else if obj.get_id() == 5 && (obj.get_x() == 98 && obj.get_y() == 2930 || obj.get_x() == 137 && obj.get_y() == 2932) {
                player.teleport(243, 96);
                player.message(&s("You climb up the ladder"));
                return;
            } else if obj.get_id() == 629 {
                player.teleport(576, 3580);
                player.message(&s("You go up the stairs"));
                return;
            } else if obj.get_id() == 621 {
                player.teleport(606, 3556);
                player.message(&s("You go up the stairs"));
                return;
            } else if obj.get_id() == 223 && obj.get_x() == 271 && obj.get_y() == 3340 {
                if player.get_cache().has_key(&s("miniquest_dwarf_youth_rescue")) {
                    player.teleport_3(329, 3419, false);
                } else {
                    player.message(&s("you don't have access to this area"));
                }
                return;
            } else if obj.get_id() == 5 && obj.get_x() == 329 && obj.get_y() == 3418 {
                player.teleport_3(271, 3339, false);
                return;
            } else if obj.get_id() == 41 {
                if obj.get_x() == 516 && obj.get_y() == 1479 {
                    player.message(&s("You go up the stairs"));
                    player.teleport_3(516, 2426, false);
                    return;
                } else if obj.get_x() == 316 && obj.get_y() == 546 {
                    player.message(&s("You go up the stairs"));
                    player.teleport_3(316, 1493, false);
                    return;
                }
            }
            let tele_point: TelePoint = player.get_world().get_server().get_entity_handler().get_object_tele_point(&obj.get_location(), command);
            if !tele_point.is_null() {
                player.teleport_3(tele_point.get_x(), tele_point.get_y(), false);
            } else if obj.get_id() == 487 {
                player.message(&s("You pull the lever"));
                player.teleport(567, 3330);
                Functions::delay().await;
                if player.get_x() == 567 && player.get_y() == 3330 {
                    Functions::display_teleport_bubble(player, player.get_x(), player.get_y(), false);
                }
            } else if obj.get_id() == 488 {
                player.message(&s("You pull the lever"));
                player.teleport(282, 3019);
                Functions::delay().await;
                if player.get_x() == 282 && player.get_y() == 3019 {
                    Functions::display_teleport_bubble(player, player.get_x(), player.get_y(), false);
                }
            } else if obj.get_id() == 349 {
                player.player_server_message(MessageType::QUEST, &s("You pull the lever"));
                player.teleport(621, 596);
                Functions::delay().await;
                if player.get_x() == 621 && player.get_y() == 596 {
                    Functions::display_teleport_bubble(player, player.get_x(), player.get_y(), false);
                }
            } else if obj.get_id() == 348 {
                let skip: bool = player.get_cache().has_key(&s("hide_wild_lever_warn")) && player.get_cache().get_boolean(&s("hide_wild_lever_warn")).unwrap();
                let mut teleport: bool = false;
                if !skip {
                    player.player_server_message(MessageType::QUEST, &s("warning pulling this lever will teleport you deep into the wilderness"));
                    player.player_server_message(MessageType::QUEST, &s("Are you sure you wish to pull it?"));
                    let menu: i32 = Functions::multi(player, &arr!([s("Yes I'm brave"), s("Eeep the wilderness no thankyou"), s("Yes please, don't show this message again")])).await;
                    if menu == 0 || menu == 2 {
                        if menu == 2 {
                            player.get_cache().store(&s("hide_wild_lever_warn"), Some(true));
                        }
                        teleport = true;
                    }
                }
                if skip || teleport {
                    player.message(&s("you pull the lever"));
                    player.teleport(180, 128);
                    Functions::display_teleport_bubble(player, player.get_x(), player.get_y(), false);
                    Functions::delay().await;
                    if player.get_x() == 180 && player.get_y() == 128 {
                        Functions::display_teleport_bubble(player, player.get_x(), player.get_y(), false);
                    }
                }
            } else if obj.get_id() == 776 {
                if player.get_carried_items().has_catalog_id_2(ItemId::PARAMAYA_REST_TICKET.id(), &Optional::of(&Some(false))) {
                    player.get_carried_items().remove(&Item::new(ItemId::PARAMAYA_REST_TICKET.id()));
                    player.message(&s("The barman takes your ticket and allows you up to"));
                    player.message(&s("the dormitory."));
                    player.teleport(395, 2713);
                    player.message(&s("You climb up the ladder"));
                } else {
                    let kaleb: Npc = Functions::ifnearvisnpc(player, NpcId::KALEB.id(), 10);
                    if !kaleb.is_null() {
                        player.message(&s("You need a ticket to access the dormitory"));
                        Functions::npcsay(player, &kaleb, &arr!([s("You can buy a ticket to the dormitory from me."), s("And have a lovely nights rest.")])).await;
                    } else {
                        player.message(&s("Kaleb is busy at the moment."));
                    }
                }
            } else if obj.get_id() == 198 && obj.get_x() == 251 && obj.get_y() == 468 {
                if !player.get_cache().has_key(&s("prayer_guild")) {
                    let abbot: Npc = player.get_world().get_npc_5(NpcId::ABBOT_LANGLEY.id(), 249, 252, 458, 468);
                    if !abbot.is_null() {
                        Functions::npcsay(player, &abbot, &arr!([s("Only members of our order can go up there")])).await;
                        let op: i32 = Functions::multi_4(player, &abbot, false, &arr!([s("Well can i join your order?"), s("Oh sorry")])).await;
                        if op == 0 {
                            Functions::say_3(player, &abbot, &arr!([s("Well can I join your order?")])).await;
                            if Functions::get_current_level(player, Skill::PRAYER().get().id().unwrap()) >= 31 {
                                Functions::npcsay(player, &abbot, &arr!([s("Ok I see you are someone suitable for our order"), s("You may join")])).await;
                                player.get_cache().set(&s("prayer_guild"), 1);
                                player.teleport_3(251, 1411, false);
                                player.message(&s("You climb up the ladder"));
                            } else {
                                Functions::npcsay(player, &abbot, &arr!([s("No I feel you are not devout enough")])).await;
                                Functions::delay_1(2).await;
                                player.message(&s("You need a prayer level of 31"));
                            }
                        } else if op == 1 {
                            Functions::say_3(player, &abbot, &arr!([s("Oh Sorry")])).await;
                        }
                    } else {
                        player.message(&s("Abbot Langley is busy at the moment."));
                    }
                } else {
                    player.teleport_3(251, 1411, false);
                    player.message(&s("You climb up the ladder"));
                }
            } else if obj.get_id() == 223 && obj.get_x() == 274 && obj.get_y() == 566 {
                if Functions::get_current_level(player, Skill::MINING().get().id().unwrap()) < 60 {
                    let dwarf: Npc = player.get_world().get_npc_5(NpcId::DWARF_MINING_GUILD.id(), 272, 277, 563, 567);
                    if !dwarf.is_null() {
                        Functions::npc_yell(player, &dwarf, &arr!([s("Sorry only the top miners are allowed in there")]));
                    }
                    Functions::delay_1(2).await;
                    player.message(&s("You need a mining level of 60 to enter"));
                } else {
                    player.teleport_3(274, 3397, false);
                }
            } else if obj.get_id() == 199 {
                if !player.get_carried_items().has_catalog_id_2(ItemId::DISK_OF_RETURNING.id(), &Optional::of(&Some(false))) {
                    Functions::mes(&arr!([s("you seem to be missing a disk to use the ladder")]));
                    Functions::delay_1(3).await;
                } else {
                    Functions::mes(&arr!([s("You climb down the ladder")]));
                    Functions::delay_1(2).await;
                    let off_x: i32 = DataConversions::random(0, 4) - 2;
                    let off_y: i32 = DataConversions::random(0, 4) - 2;
                    player.teleport(305 + off_x, 3300 + off_y);
                    ActionSender::send_player_on_black_hole(player);
                }
            } else if obj.get_id() == 342 && obj.get_x() == 611 && obj.get_y() == 601 {
                let paladin_guard: Npc = Functions::ifnearvisnpc(player, NpcId::PALADIN.id(), 4);
                if !paladin_guard.is_null() {
                    Functions::npc_yell(player, &paladin_guard, &arr!([s("Stop right there")]));
                    paladin_guard.set_chasing(player);
                    Functions::delay_1(2).await;
                    if player.in_combat() {
                        return;
                    }
                }
                let coords: Array<i32> = self.coord_modifier(player, true, obj);
                player.teleport_3(coords.at(0), coords.at(1), false);
                player.message(&cat!("You ", command.replace(&s("-"), &s(" ")), " the ", obj.get_game_object_def().get_name().to_lower_case()));
            } else if obj.get_id() == 249 && obj.get_x() == 98 && obj.get_y() == 3537 {
                let ladder_attendant: Npc = player.get_world().get_npc_5(NpcId::FAIRY_LADDER_ATTENDANT.id(), 99, 99, 3537, 3537);
                if !ladder_attendant.is_null() {
                    Functions::npcsay(player, &ladder_attendant, &arr!([s("This ladder leaves Zanaris"), s("It leads to near Al Kharid in your mortal realm"), s("You won't be able to return this way"), s("Are you sure you have sampled your fill of delights from our market?")])).await;
                    let m: i32 = Functions::multi_3(player, &ladder_attendant, &arr!([s("I think I'll stay down here a bit longer"), s("Yes, I'm ready to leave")])).await;
                    if m == 1 {
                        player.message(&s("You climb up the ladder"));
                        player.teleport_3(98, 706, false);
                    }
                }
            } else if obj.get_id() == 1187 && obj.get_x() == 446 && obj.get_y() == 3367 {
                player.teleport_3(222, 110, false);
            } else if obj.get_id() == 331 && obj.get_x() == 150 && obj.get_y() == 558 {
                player.teleport_3(151, 1505, false);
            } else if obj.get_id() == 6 && obj.get_x() == 282 && obj.get_y() == 185 && !Functions::config().f().member_world.get() {
                player.message(&player.f().member_message.get());
            } else if obj.get_id() == 6 && obj.get_x() == 148 && obj.get_y() == 1507 {
                player.teleport_3(148, 563, false);
            } else if command.equals(&s("climb-up")) || command.equals(&s("climb up")) || command.equals(&s("go up")) {
                let coords: Array<i32> = self.coord_modifier(player, true, obj);
                player.teleport_3(coords.at(0), coords.at(1), false);
                player.message(&cat!("You ", command.replace(&s("-"), &s(" ")), " the ", obj.get_game_object_def().get_name().to_lower_case()));
            } else if command.equals(&s("climb-down")) || command.equals(&s("climb down")) || command.equals(&s("go down")) {
                let coords: Array<i32> = self.coord_modifier(player, false, obj);
                player.teleport_3(coords.at(0), coords.at(1), false);
                player.message(&cat!("You ", command.replace(&s("-"), &s(" ")), " the ", obj.get_game_object_def().get_name().to_lower_case()));
            }
        })
    }
    pub fn coord_modifier(&self, player: &Player, up: bool, object: &GameObject) -> Array<i32> {
        if object.get_game_object_def().get_height() <= 1 {
            return arr!([player.get_x(), Formulae::get_new_y(player.get_y(), up)]);
        }
        let coords: Array<i32> = arr!([object.get_x(), Formulae::get_new_y(object.get_y(), up)]);
        match object.get_direction() {
            0 => {
                coords.sub(1, if up { -object.get_game_object_def().get_height() } else { 1 });
            }
            2 => {
                coords.sub(0, if up { -object.get_game_object_def().get_height() } else { 1 });
            }
            4 => {
                coords.add(1, if up { -1 } else { object.get_game_object_def().get_height() });
            }
            6 => {
                coords.add(0, if up { -1 } else { object.get_game_object_def().get_height() });
            }
            _ => {}
        }
        return coords.clone();
    }
}
