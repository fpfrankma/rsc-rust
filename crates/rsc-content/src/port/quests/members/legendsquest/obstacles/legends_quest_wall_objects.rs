// Translated from com.openrsc.server.plugins.authentic.quests.members.legendsquest.obstacles.LegendsQuestWallObjects by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub LegendsQuestWallObjects(LegendsQuestWallObjectsFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.legendsquest.obstacles.LegendsQuestWallObjects" [OpBoundTrigger, UseBoundTrigger] {
    }
    methods {
        OP_BOUND_TRIGGER_BLOCK_OP_BOUND: fn(&Obj, &Player, &GameObject, Option<i32>) -> bool = |this, player, obj, click| LegendsQuestWallObjects::of(this).block_op_bound(player, obj, click);
        OP_BOUND_TRIGGER_ON_OP_BOUND: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, Option<i32>) -> Later<'b, ()> = |this, player, obj, click| LegendsQuestWallObjects::of(this).on_op_bound(player, obj, click);
        USE_BOUND_TRIGGER_BLOCK_USE_BOUND: fn(&Obj, &Player, &GameObject, &Item) -> bool = |this, player, obj, item| LegendsQuestWallObjects::of(this).block_use_bound(player, obj, item);
        USE_BOUND_TRIGGER_ON_USE_BOUND: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Item) -> Later<'b, ()> = |this, player, obj, item| LegendsQuestWallObjects::of(this).on_use_bound(player, obj, item);
    }
}

impl LegendsQuestWallObjects {
    pub const FLAME_WALL: i32 = 210;
    pub const RUT: i32 = 206;
    pub const ANCIENT_WALL: i32 = 212;
    pub const RUINED_WALL: i32 = 211;
    pub const TOUCH: i32 = 0;
    pub const INVESTIGATE: i32 = 1;
    pub const USE: i32 = 0;
    pub const SEARCH: i32 = 1;
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_op_bound(&self, player: &Player, obj: &GameObject, click: Option<i32>) -> bool {
        return Functions::in_array_object_objects(&obj.get_id().obj(), &arr!([LegendsQuestWallObjects::FLAME_WALL.obj(), LegendsQuestWallObjects::RUT.obj(), LegendsQuestWallObjects::ANCIENT_WALL.obj(), LegendsQuestWallObjects::RUINED_WALL.obj()]));
    }
    pub fn on_op_bound<'a>(&'a self, player: &'a Player, obj: &'a GameObject, click: Option<i32>) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == LegendsQuestWallObjects::ANCIENT_WALL {
                if click.unwrap() == LegendsQuestWallObjects::USE {
                    if player.get_cache().has_key(&s("ancient_wall_runes")) && player.get_cache().get_int(&s("ancient_wall_runes")) == 5 || player.get_quest_stage(ServerConstantsQuests::LEGENDS_QUEST) == -1 {
                        Functions::mes(&arr!([s("You walk into the darkness of the magical doorway.")]));
                        Functions::delay_1(2).await;
                        Functions::mes(&arr!([s("You walk for a short way before pushing open another door.")]));
                        Functions::delay_1(2).await;
                        if obj.get_x() == 464 && obj.get_y() == 3721 {
                            player.message(&s("You appear in a large cavern like room filled with pools of water."));
                            player.teleport(467, 3724);
                        } else {
                            Functions::mes(&arr!([s("You appear in a small walled cavern ")]));
                            Functions::delay_1(2).await;
                            player.message(&s("There seems to be an exit to the south east."));
                            player.teleport(463, 3720);
                        }
                    } else {
                        Functions::mes(&arr!([s("You see no way to use that...")]));
                        Functions::delay_1(2).await;
                        player.message(&s("Perhaps you should search it?"));
                    }
                } else if click.unwrap() == LegendsQuestWallObjects::SEARCH {
                    Functions::mes(&arr!([s("You search the wall...")]));
                    Functions::delay_1(2).await;
                    if player.get_cache().has_key(&s("ancient_wall_runes")) && player.get_cache().get_int(&s("ancient_wall_runes")) == 5 || player.get_quest_stage(ServerConstantsQuests::LEGENDS_QUEST) == -1 {
                        Functions::mes(&arr!([s("You find the word 'SMELL' marked on the wall.")]));
                        Functions::delay_1(2).await;
                        Functions::mes(&arr!([s("The outline of a door appears on the wall.")]));
                        Functions::delay_1(2).await;
                        player.message(&s("What would you like to do?."));
                        let option: i32 = Functions::multi(player, &arr!([s("Read the message on the wall."), s("Investigate the outline of the door.")])).await;
                        if option == 0 {
                            ActionSender::send_box(player, &s("Place the five in order to pass % %or your life will dwindle until the last% %All five are stones of magical power% %Place them wrong and your fate will sour% %First is of the spirit of man or beast% %Second is the place where thoughts are born% %Third is the soil from which good things grow% %Four and five are the rules all men should know% %All put together make the word of a basic sense% %And from perspective help make maps from indifference."), true);
                        } else if option == 1 {
                            self.ancient_door_walk_through(player, obj).await;
                        }
                    } else {
                        Functions::mes(&arr!([s("You find five slightly round depressions and some strange markings..")]));
                        Functions::delay_1(2).await;
                        Functions::mes(&arr!([s("There is a lot of dirt and mould growing over the markings, but you clear it out.")]));
                        Functions::delay_1(2).await;
                        Functions::mes(&arr!([s("After a while you manage to see that it is some form of message.")]));
                        Functions::delay_1(2).await;
                        Functions::mes(&arr!([s("Would you like to read it.")]));
                        Functions::delay_1(2).await;
                        let menu: i32 = Functions::multi(player, &arr!([s("Yes, I'll read it."), s("No, I won't read it.")])).await;
                        if menu == 0 {
                            ActionSender::send_box(player, &s("Place the five in order to pass % %or your life will dwindle until the last% %All five are stones of magical power% %Place them wrong and your fate will sour% %First is of the spirit of man or beast% %Second is the place where thoughts are born% %Third is the soil from which good things grow% %Four and five are the rules all men should know% %All put together make the word of a basic sense% %And from perspective help make maps from indifference."), true);
                        } else if menu == 1 {
                            player.message(&s("You decide against reading the message."));
                        }
                    }
                }
            } else if obj.get_id() == LegendsQuestWallObjects::RUINED_WALL {
                if Functions::get_current_level(player, Skill::AGILITY().get().id().unwrap()) < 50 {
                    player.message(&s("You need an agility level of 50 to jump this wall"));
                    return;
                }
                Functions::mes(&arr!([s("You take a run at the wall...")]));
                Functions::delay_1(2).await;
                if ShiloVillageUtils::succeed(player, 50) {
                    Functions::mes(&arr!([s("You take a good run up and sail majestically over the wall.")]));
                    Functions::delay_1(2).await;
                    Functions::mes(&arr!([s("You land perfectly and stand ready for action.")]));
                    Functions::delay_1(2).await;
                } else {
                    Functions::mes(&arr!([s("You fail to jump the wall properly and clip the wall with your leg.")]));
                    Functions::delay_1(2).await;
                    Functions::mes(&arr!([s("You're spun around mid air and hit the floor heavily.")]));
                    Functions::delay_1(2).await;
                    Functions::mes(&arr!([s("The fall knocks the wind out of you.")]));
                    Functions::delay_1(2).await;
                    player.damage(6);
                    Functions::say_3(player, &null(), &arr!([s("Ughhh!")])).await;
                }
                if player.get_y() >= 3729 {
                    player.teleport(457, 3727);
                } else {
                    player.teleport(455, 3729);
                }
            } else if obj.get_id() == LegendsQuestWallObjects::FLAME_WALL {
                if player.get_carried_items().has_catalog_id_2(ItemId::MAGICAL_FIRE_PASS.id(), &Optional::of(&Some(false))) {
                    Functions::do_wall_move_player(obj, player, 210, 640 * 8, false);
                    player.message(&s("You feel completely fine to walk through these flames.."));
                    return;
                } else {
                    if click.unwrap() == LegendsQuestWallObjects::TOUCH {
                        Functions::mes(&arr!([s("You walk blindly into the intense heat of the supernatural flames.")]));
                        Functions::delay_1(3).await;
                        if DataConversions::random(0, 9) <= 3 {
                            Functions::mes(&arr!([s("The heat is so intense that it burns you.")]));
                            Functions::delay_1(2).await;
                            player.damage(f64::ceil((player.get_skills().get_level(Skill::HITS().get().id().unwrap()) as f64) / 10.0 + 1.0) as i32);
                            Functions::say_3(player, &null(), &arr!([s("Owwww!")])).await;
                        } else {
                            Functions::mes(&arr!([s("The heat is intense and just before you burn yourself,")]));
                            Functions::delay_1(2).await;
                            Functions::mes(&arr!([s("you pull your hand out of the way of the flame.")]));
                            Functions::delay_1(2).await;
                            Functions::say_3(player, &null(), &arr!([s("Whew!")])).await;
                        }
                    } else if click.unwrap() == LegendsQuestWallObjects::INVESTIGATE {
                        match player.get_quest_stage(ServerConstantsQuests::LEGENDS_QUEST) {
                            2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | -1 => {
                                Functions::mes(&arr!([s("You look closely at the flames, they seem to form a straight wall.")]));
                                Functions::delay_1(2).await;
                                Functions::mes(&arr!([s("Something about them looks very strange, they look completely supernatural.")]));
                                Functions::delay_1(2).await;
                                Functions::mes(&arr!([s("For example, they seem to appear to come from straight out of the ground.")]));
                                Functions::delay_1(2).await;
                                Functions::say_3(player, &null(), &arr!([s("Mmmm, pretty!")])).await;
                                if player.get_x() >= 450 && player.get_x() <= 455 && player.get_y() >= 3704 && player.get_y() <= 3711 || player.get_x() == 456 && player.get_y() >= 3707 && player.get_y() <= 3708 || player.get_x() == 449 && player.get_y() >= 3707 && player.get_y() <= 3708 {
                                    player.message(&s("What would you like to do?"));
                                    let leave: i32 = Functions::multi(player, &arr!([s("Leap out of the flaming Octagram..."), s("Attract Shamans's attention.")])).await;
                                    if leave == 0 {
                                        Functions::mes(&arr!([s("This is quite dangerous, but you find a suitable location to jump.")]));
                                        Functions::delay_1(2).await;
                                        player.teleport(453, 3705);
                                        Functions::delay_1(2).await;
                                        Functions::mes(&arr!([s("You take a run up...")]));
                                        Functions::delay_1(2).await;
                                        let burn_deg_rnd: i32 = DataConversions::random(0, 5);
                                        if burn_deg_rnd <= 2 {
                                            Functions::mes(&arr!([s("You sail over the tops of the flames, just getting slightly burnt by the flames...")]));
                                            Functions::delay_1(2).await;
                                            player.damage(DataConversions::random(3, 7));
                                        } else if burn_deg_rnd <= 4 {
                                            Functions::mes(&arr!([s("You get severly burned as you jump across the flames...")]));
                                            Functions::delay_1(2).await;
                                            player.damage(DataConversions::random(8, 17));
                                        } else if burn_deg_rnd <= 5 {
                                            Functions::mes(&arr!([s("You get severly burned as you jump across the flames...")]));
                                            Functions::delay_1(2).await;
                                            Functions::mes(&arr!([s("You feel very un well..")]));
                                            Functions::delay_1(2).await;
                                            player.damage(DataConversions::random(18, 37));
                                        }
                                        player.teleport(455, 3702);
                                    } else if leave == 1 {
                                        let ungadulu: Npc = Functions::ifnearvisnpc(player, NpcId::UNGADULU.id(), 8);
                                        if ungadulu.is_null() {
                                            Functions::addnpc_world_int_int_int_int(&player.get_world(), NpcId::UNGADULU.id(), 453, 3707, 60000 * 5);
                                        }
                                        LegendsQuestUngadulu::ungadulu_wall_dialogue(player, &ungadulu, -1).await;
                                    }
                                } else {
                                    Functions::mes(&arr!([s("You see a white clad figure in the midst of the flames...")]));
                                    Functions::delay_1(2).await;
                                    let ungadulu: Npc = Functions::ifnearvisnpc(player, NpcId::UNGADULU.id(), 8);
                                    if ungadulu.is_null() {
                                        Functions::addnpc_world_int_int_int_int(&player.get_world(), NpcId::UNGADULU.id(), 453, 3707, 60000 * 5);
                                    }
                                    LegendsQuestUngadulu::ungadulu_wall_dialogue(player, &ungadulu, -1).await;
                                }
                            }
                            _ => {}
                        }
                    }
                }
            }
            if obj.get_id() == LegendsQuestWallObjects::RUT {
                player.message(&s("This looks like a rut has been etched into the ground."));
            }
        })
    }
    pub fn block_use_bound(&self, player: &Player, obj: &GameObject, item: &Item) -> bool {
        return obj.get_id() == LegendsQuestWallObjects::FLAME_WALL || obj.get_id() == LegendsQuestWallObjects::ANCIENT_WALL;
    }
    pub fn on_use_bound<'a>(&'a self, player: &'a Player, obj: &'a GameObject, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == LegendsQuestWallObjects::FLAME_WALL {
                match ItemId::get_by_id(Some(item.get_catalog_id())).checked() {
                    ItemId::BLESSED_GOLDEN_BOWL_WITH_PURE_WATER => {
                        player.message(&s("You splash some pure water on the flames"));
                        if !player.get_cache().has_key(&s("douse_flames")) {
                            player.get_cache().set(&s("douse_flames"), 1);
                        } else {
                            let pour_count: i32 = player.get_cache().get_int(&s("douse_flames"));
                            player.get_cache().set(&s("douse_flames"), pour_count + 1);
                            if pour_count >= 4 {
                                player.get_cache().remove(&s("douse_flames"));
                                player.message(&s("The pure water in the golden bowl has run out..."));
                                player.get_carried_items().remove(&Item::new(item.get_catalog_id()));
                                player.get_carried_items().get_inventory().add(&Item::new(ItemId::BLESSED_GOLDEN_BOWL.id()));
                            }
                        }
                        player.message(&s("You quickly walk over the doused flames."));
                        Functions::do_wall_move_player(obj, player, 206, 640 * 8, true);
                    }
                    ItemId::BUCKET_OF_WATER | ItemId::JUG_OF_WATER | ItemId::BOWL_OF_WATER | ItemId::VIAL | ItemId::GOLDEN_BOWL_WITH_PURE_WATER => {
                        Functions::mes(&arr!([s("The water seems to evaporate in a cloud of steam")]));
                        Functions::delay_1(2).await;
                        Functions::mes(&arr!([s("before it gets anywhere near the flames.")]));
                        Functions::delay_1(2).await;
                    }
                    _ => {
                        player.message(&s("Nothing interesting happens"));
                    }
                }
            } else if obj.get_id() == LegendsQuestWallObjects::ANCIENT_WALL {
                match ItemId::get_by_id(Some(item.get_catalog_id())).checked() {
                    ItemId::AIR_RUNE | ItemId::FIRE_RUNE | ItemId::BLOOD_RUNE | ItemId::WATER_RUNE | ItemId::COSMIC_RUNE | ItemId::NATURE_RUNE | ItemId::DEATH_RUNE | ItemId::BODY_RUNE | ItemId::LIFE_RUNE | ItemId::CHAOS_RUNE => {
                        if player.get_cache().has_key(&s("ancient_wall_runes")) && player.get_cache().get_int(&s("ancient_wall_runes")) == 5 || player.get_quest_stage(ServerConstantsQuests::LEGENDS_QUEST) == -1 {
                            self.ancient_door_walk_through(player, obj).await;
                        } else {
                            self.runes_fail(player, item);
                        }
                    }
                    ItemId::SOUL_RUNE => {
                        if player.get_cache().has_key(&s("ancient_wall_runes")) && player.get_cache().get_int(&s("ancient_wall_runes")) == 5 || player.get_quest_stage(ServerConstantsQuests::LEGENDS_QUEST) == -1 {
                            self.ancient_door_walk_through(player, obj).await;
                        } else if !player.get_cache().has_key(&s("ancient_wall_runes")) {
                            player.get_carried_items().remove(&Item::new(ItemId::SOUL_RUNE.id()));
                            Functions::mes(&arr!([s("You slide the Soul-Rune into the first depression...")]));
                            Functions::delay_1(2).await;
                            Functions::mes(&arr!([s("It glows slightly and merges with the wall.")]));
                            Functions::delay_1(2).await;
                            Functions::mes(&arr!([s("The letter 'S' appears where the Soul-Rune merged with the door.")]));
                            Functions::delay_1(2).await;
                            player.get_cache().put(&s("ancient_wall_runes"), &Object::from(1_i32));
                        } else {
                            self.runes_fail(player, item);
                        }
                    }
                    ItemId::MIND_RUNE => {
                        if player.get_cache().has_key(&s("ancient_wall_runes")) && player.get_cache().get_int(&s("ancient_wall_runes")) == 5 || player.get_quest_stage(ServerConstantsQuests::LEGENDS_QUEST) == -1 {
                            self.ancient_door_walk_through(player, obj).await;
                        } else if player.get_cache().has_key(&s("ancient_wall_runes")) && player.get_cache().get_int(&s("ancient_wall_runes")) == 1 {
                            player.get_carried_items().remove(&Item::new(ItemId::MIND_RUNE.id()));
                            Functions::mes(&arr!([s("You slide the Mind-Rune into the second slot depression...")]));
                            Functions::delay_1(2).await;
                            Functions::mes(&arr!([s("It glows slightly and merges with the wall.")]));
                            Functions::delay_1(2).await;
                            Functions::mes(&arr!([s("The letter 'M' appears where the Mind-Rune merged with the door.")]));
                            Functions::delay_1(2).await;
                            player.get_cache().put(&s("ancient_wall_runes"), &Object::from(2_i32));
                        } else {
                            self.runes_fail(player, item);
                        }
                    }
                    ItemId::EARTH_RUNE => {
                        if player.get_cache().has_key(&s("ancient_wall_runes")) && player.get_cache().get_int(&s("ancient_wall_runes")) == 5 || player.get_quest_stage(ServerConstantsQuests::LEGENDS_QUEST) == -1 {
                            self.ancient_door_walk_through(player, obj).await;
                        } else if player.get_cache().has_key(&s("ancient_wall_runes")) && player.get_cache().get_int(&s("ancient_wall_runes")) == 2 {
                            player.get_carried_items().remove(&Item::new(ItemId::EARTH_RUNE.id()));
                            Functions::mes(&arr!([s("You slide the Earth-Rune into the third depression...")]));
                            Functions::delay_1(2).await;
                            Functions::mes(&arr!([s("It glows slightly and merges with the wall.")]));
                            Functions::delay_1(2).await;
                            Functions::mes(&arr!([s("The letter 'E' appears where the Earth-Rune merged with the door.")]));
                            Functions::delay_1(2).await;
                            player.get_cache().put(&s("ancient_wall_runes"), &Object::from(3_i32));
                        } else {
                            self.runes_fail(player, item);
                        }
                    }
                    ItemId::LAW_RUNE => {
                        if player.get_cache().has_key(&s("ancient_wall_runes")) && player.get_cache().get_int(&s("ancient_wall_runes")) == 5 || player.get_quest_stage(ServerConstantsQuests::LEGENDS_QUEST) == -1 {
                            self.ancient_door_walk_through(player, obj).await;
                        } else if player.get_cache().has_key(&s("ancient_wall_runes")) && (player.get_cache().get_int(&s("ancient_wall_runes")) == 3 || player.get_cache().get_int(&s("ancient_wall_runes")) == 4) {
                            let get_rune_count: i32 = player.get_cache().get_int(&s("ancient_wall_runes"));
                            player.get_carried_items().remove(&Item::new(ItemId::LAW_RUNE.id()));
                            if get_rune_count == 4 {
                                player.get_cache().put(&s("ancient_wall_runes"), &Object::from(5_i32));
                                Functions::mes(&arr!([s("You slide the Law-Rune into the fifth depression...")]));
                                Functions::delay_1(2).await;
                                Functions::mes(&arr!([s("It glows slightly and merges with the wall.")]));
                                Functions::delay_1(2).await;
                                Functions::mes(&arr!([s("The letter 'L' appears where the Law-Rune merged with the door.")]));
                                Functions::delay_1(2).await;
                                self.ancient_door_walk_through(player, obj).await;
                            } else {
                                Functions::mes(&arr!([s("You slide the Law-Rune into the fourth depression...")]));
                                Functions::delay_1(2).await;
                                Functions::mes(&arr!([s("It glows slightly and merges with the wall.")]));
                                Functions::delay_1(2).await;
                                Functions::mes(&arr!([s("The letter 'L' appears where the Law-Rune merged with the door.")]));
                                Functions::delay_1(2).await;
                                player.get_cache().put(&s("ancient_wall_runes"), &Object::from(get_rune_count + 1));
                            }
                        } else {
                            self.runes_fail(player, item);
                        }
                    }
                    _ => {
                        player.message(&s("Nothing interesting happens"));
                    }
                }
            }
        })
    }
    pub fn ancient_door_walk_through<'a>(&'a self, player: &'a Player, obj: &'a GameObject) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::mes(&arr!([s("You see a small door outline starting to form in the wall.")]));
            Functions::delay_1(2).await;
            Functions::mes(&arr!([s("And then a well formed door handle emerges, suddenly the door cracks open.")]));
            Functions::delay_1(2).await;
            player.message(&s("Would you like to go through?"));
            let go_through: i32 = Functions::multi(player, &arr!([s("Yes, I'll go through."), s("No, I'll stay here.")])).await;
            if go_through == 0 {
                Functions::mes(&arr!([s("You walk into the darkness of the magical doorway.")]));
                Functions::delay_1(2).await;
                Functions::mes(&arr!([s("You walk for a short way before pushing open another door.")]));
                Functions::delay_1(2).await;
                if obj.get_x() == 464 && obj.get_y() == 3721 {
                    player.message(&s("You appear in a large cavern like room filled with pools of water."));
                    player.teleport(467, 3724);
                } else {
                    Functions::mes(&arr!([s("You appear in a small walled cavern ")]));
                    Functions::delay_1(2).await;
                    player.message(&s("There seems to be an exit to the south east."));
                    player.teleport(463, 3720);
                }
            } else if go_through == 1 {
                player.message(&s("You decide to stay where you are."));
            }
        })
    }
    pub fn runes_fail(&self, player: &Player, item: &Item) {
        player.message(&s("The rune stone burns red hot in your hand, you drop it to the floor."));
        player.damage(DataConversions::random(1, 5));
        player.get_carried_items().remove(&Item::new(item.get_catalog_id()));
        Functions::addobject(item.get_catalog_id(), 1, player.get_x(), player.get_y(), player);
    }
}
