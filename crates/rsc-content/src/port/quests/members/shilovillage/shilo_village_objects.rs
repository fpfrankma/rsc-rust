// Translated from com.openrsc.server.plugins.authentic.quests.members.shilovillage.ShiloVillageObjects by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub ShiloVillageObjects(ShiloVillageObjectsFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.shilovillage.ShiloVillageObjects" [OpLocTrigger, UseLocTrigger] {
    }
    methods {
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| ShiloVillageObjects::of(this).block_op_loc(player, obj, command);
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, command| ShiloVillageObjects::of(this).on_op_loc(player, obj, command);
        USE_LOC_TRIGGER_BLOCK_USE_LOC: fn(&Obj, &Player, &GameObject, &Item) -> bool = |this, player, obj, item| ShiloVillageObjects::of(this).block_use_loc(player, obj, item);
        USE_LOC_TRIGGER_ON_USE_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Item) -> Later<'b, ()> = |this, player, obj, item| ShiloVillageObjects::of(this).on_use_loc(player, obj, item);
    }
}

impl ShiloVillageObjects {
    pub const SPEC_STONE: i32 = 674;
    pub const BUMPY_DIRT: i32 = 651;
    pub const PILE_OF_RUBBLE: i32 = 670;
    pub const SMASHED_TABLE: i32 = 697;
    pub const WET_ROCKS: i32 = 696;
    pub const CAVE_SACK: i32 = 783;
    pub const ROTTEN_GALLOWS: i32 = 682;
    pub const PILE_OF_RUBBLE_TATTERED_SCROLL: i32 = 683;
    pub const BRIDGE_BLOCKADE: i32 = 691;
    pub const WELL_STACKED_ROCKS: i32 = 688;
    pub const TOMB_DOLMEN_HANDHOLDS: i32 = 690;
    pub const SEARCH_TREE_FOR_ENTRANCE: i32 = 573;
    pub const HILLSIDE_ENTRANCE: i32 = 572;
    pub const RASH_EXIT_DOOR: i32 = 583;
    pub const METALLIC_DUNGEON_GATE: i32 = 577;
    pub const CLIMB_CAVE_ROCKS: i32 = 719;
    pub const TOMB_DOORS: i32 = 794;
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        return Functions::in_array_object_objects(&obj.get_id().obj(), &arr!([ShiloVillageObjects::SPEC_STONE.obj(), ShiloVillageObjects::BUMPY_DIRT.obj(), ShiloVillageObjects::PILE_OF_RUBBLE.obj(), ShiloVillageObjects::SMASHED_TABLE.obj(), ShiloVillageObjects::WET_ROCKS.obj(), ShiloVillageObjects::CAVE_SACK.obj(), ShiloVillageObjects::ROTTEN_GALLOWS.obj(), ShiloVillageObjects::PILE_OF_RUBBLE_TATTERED_SCROLL.obj(), ShiloVillageObjects::WELL_STACKED_ROCKS.obj(), ShiloVillageObjects::TOMB_DOLMEN_HANDHOLDS.obj(), ShiloVillageObjects::SEARCH_TREE_FOR_ENTRANCE.obj(), ShiloVillageObjects::HILLSIDE_ENTRANCE.obj(), ShiloVillageObjects::RASH_EXIT_DOOR.obj(), ShiloVillageObjects::METALLIC_DUNGEON_GATE.obj(), ShiloVillageObjects::CLIMB_CAVE_ROCKS.obj(), ShiloVillageObjects::TOMB_DOORS.obj()])) || obj.get_id() == ShiloVillageObjects::BRIDGE_BLOCKADE && command.equals_ignore_case(&s("Investigate"));
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == ShiloVillageObjects::TOMB_DOORS {
                if command.equals_ignore_case(&s("Open")) {
                    if player.get_cache().has_key(&s("tomb_door_shilo")) {
                        if player.get_y() >= 3632 {
                            Functions::changeloc_3(obj, 800, 497);
                            player.teleport(377, 3631);
                        } else {
                            Functions::changeloc_3(obj, 800, 497);
                            player.teleport(377, 3633);
                        }
                        return;
                    }
                    player.message(&s("This door is completely sealed, it is very ornately carved."));
                } else if command.equals_ignore_case(&s("Search")) {
                    Functions::mes(&arr!([s("The door is ornately carved with depictions of skeletal warriors.")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("You notice that some of the skeletal warriors depictions are not complete.")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("Instead, there are reccesses were some of the bones should be.")]));
                    Functions::delay_1(3).await;
                    player.message(&s("There are three recesses."));
                }
            } else if obj.get_id() == ShiloVillageObjects::CLIMB_CAVE_ROCKS {
                if player.get_fatigue() >= 150000 {
                    player.message(&s("You are too fatigued to go any further."));
                    return;
                }
                if !player.get_carried_items().get_equipment().has_equipped(ItemId::BEADS_OF_THE_DEAD.id()) {
                    if obj.get_y() > player.get_y() {
                        player.message(&s("@red@You simply cannot concentrate enough to climb down the rocks."));
                    } else {
                        player.message(&s("@red@You simply cannot concentrate enough to climb up the rocks."));
                    }
                    return;
                }
                player.message(&s("You carefully pick your way through the rocks."));
                player.teleport(349, 3618);
                if ShiloVillageUtils::succeed(player, 32) {
                    Functions::delay_1(2).await;
                    if obj.get_y() == 3619 {
                        player.teleport(348, 3616);
                        Functions::delay_1(2).await;
                        player.message(&s("You manage to carefully clamber up."));
                    } else {
                        player.teleport(348, 3620);
                        Functions::delay_1(2).await;
                        player.message(&s("You manage to carefully clamber down."));
                    }
                } else {
                    player.message(&s("@red@You fall!"));
                    Functions::delay_1(2).await;
                    player.teleport(348, 3620);
                    player.message(&s("You take damage!"));
                    player.damage(3);
                    Functions::delay_1(2).await;
                    player.damage(0);
                    Functions::say_3(player, &null(), &arr!([s("Ooooff!")])).await;
                }
                player.inc_exp(Skill::AGILITY().get().id().unwrap(), 5, true);
            } else if obj.get_id() == ShiloVillageObjects::METALLIC_DUNGEON_GATE {
                if command.equals_ignore_case(&s("Open")) {
                    if player.get_y() >= 3616 {
                        Functions::changeloc_3(obj, 640 * 3, 181);
                        player.teleport(348, 3614);
                        return;
                    }
                    player.message(&s("The gates feel unearthly cold to the touch!"));
                    player.message(&s("Are you sure you want to go through?"));
                    let menu: i32 = Functions::multi(player, &arr!([s("Yes, I am completely fearless!"), s("Err, I'm having second thoughts now!")])).await;
                    if menu == 0 {
                        if !player.get_carried_items().get_equipment().has_equipped(ItemId::BEADS_OF_THE_DEAD.id()) {
                            Functions::changeloc_3(obj, 640 * 3, 181);
                            player.teleport(348, 3616);
                            player.damage(Functions::get_current_level(player, Skill::HITS().get().id().unwrap()) / 2 + 1);
                            if Functions::get_current_level(player, Skill::HITS().get().id().unwrap()) > 0 {
                                Functions::mes(&arr!([s("@red@You feel invisible hands starting to choke you...")]));
                                Functions::delay_1(3).await;
                                player.teleport(348, 3614);
                                Functions::delay_1(2).await;
                                Functions::say_3(player, &null(), &arr!([s("*Cough*"), s("*Choke*")])).await;
                                player.message(&s("@red@You can barely manage to crawl back through the gates..."));
                                Functions::say_3(player, &null(), &arr!([s("*Cough*"), s("*Choke*"), s("*...*"), s("* Gaaaa....*")])).await;
                            }
                        } else {
                            Functions::changeloc_3(obj, 640 * 3, 181);
                            player.teleport(348, 3616);
                            Functions::display_teleport_bubble(player, player.get_x(), player.get_y(), false);
                            player.message(&s("@red@The Beads of the dead start to glow..."));
                        }
                    } else if menu == 1 {
                        player.teleport(348, 3614);
                        player.message(&s("You manage to pull your spineless body away from the ancient gates."));
                    }
                } else if command.equals_ignore_case(&s("Search")) {
                    Functions::mes(&arr!([s("There is an ancient symbol on the gate.")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("It looks like a human figure with something around it's neck.")]));
                    Functions::delay_1(3).await;
                    player.message(&s("It looks pretty scary."));
                }
            } else if obj.get_id() == ShiloVillageObjects::RASH_EXIT_DOOR {
                if !player.get_carried_items().get_equipment().has_equipped(ItemId::BEADS_OF_THE_DEAD.id()) {
                    Functions::mes(&arr!([s("@red@You feel invisible hands starting to choke you...")]));
                    Functions::delay_1(3).await;
                    player.damage(18);
                }
                if command.equals_ignore_case(&s("Open")) {
                    Functions::mes(&arr!([s("The door seems to be locked!")]));
                    Functions::delay_1(3).await;
                    Functions::say_3(player, &null(), &arr!([s("Oh no, I'm going to be stuck in here forever!"), s("How will I ever get out!"), s("I'm too young to die!")])).await;
                } else if command.equals_ignore_case(&s("Search")) {
                    player.message(&s("You can see a small recepticle, not unlike the one on the opposite side of the door!"));
                }
            } else if obj.get_id() == ShiloVillageObjects::HILLSIDE_ENTRANCE {
                if command.equals_ignore_case(&s("Open")) {
                    Functions::mes(&arr!([s("There seems to be some sort of recepticle,")]));
                    Functions::delay_1(3).await;
                    player.message(&s("perhaps it needs a key?"));
                    if !player.get_cache().has_key(&s("can_chisel_bone")) && player.get_quest_stage(ServerConstantsQuests::SHILO_VILLAGE) == 7 {
                        player.get_cache().store(&s("can_chisel_bone"), Some(true));
                    }
                } else if command.equals_ignore_case(&s("Search")) {
                    Functions::mes(&arr!([s("Examining the door, you see that it has a very strange lock.")]));
                    Functions::delay_1(3).await;
                    player.message(&s("Ewww...it seems to be made out of bone!"));
                    if !player.get_cache().has_key(&s("can_chisel_bone")) && player.get_quest_stage(ServerConstantsQuests::SHILO_VILLAGE) == 7 {
                        player.get_cache().store(&s("can_chisel_bone"), Some(true));
                    }
                }
            } else if obj.get_id() == ShiloVillageObjects::SEARCH_TREE_FOR_ENTRANCE {
                if player.get_quest_stage(ServerConstantsQuests::SHILO_VILLAGE) == -1 {
                    player.message(&s("You find nothing significant."));
                    return;
                }
                Functions::mes(&arr!([s("You pull the trees apart...")]));
                Functions::delay_1(3).await;
                player.message(&s("...and reveal an ancient doorway set into the side of the hill!"));
                Functions::delay_1(4).await;
                let entrance: GameObject = GameObject::new_5(&player.get_world(), &Point::location(350, 782), ShiloVillageObjects::HILLSIDE_ENTRANCE, 2, 0);
                Functions::addloc(&entrance);
                Functions::addloc_3(&player.get_world(), &GameObject::new_5(&player.get_world(), &Point::location(350, 782), 398, 2, 0).get_loc(), 15000);
            } else if obj.get_id() == ShiloVillageObjects::TOMB_DOLMEN_HANDHOLDS {
                Functions::mes(&arr!([s("You start to climb up the side of the rock wall using the hand holds")]));
                Functions::delay_1(3).await;
                if ShiloVillageUtils::succeed(player, 32) {
                    player.message(&s("You push your way through a cunningly designed trap door.."));
                    player.teleport(471, 836);
                    Functions::delay().await;
                    player.message(&s("And appear in bright sunshine and the salty sea air."));
                } else {
                    player.message(&s("You get halfway but loose your grip."));
                    Functions::mes(&arr!([s("You fall back to the floor.")]));
                    Functions::delay_1(3).await;
                    player.teleport(380, 3692);
                    Functions::say_3(player, &null(), &arr!([s("Ahhhhh!")])).await;
                    player.damage(Functions::get_current_level(player, Skill::HITS().get().id().unwrap()) / 10);
                    Functions::mes(&arr!([s("And it knocks the wind out of you.")]));
                    Functions::delay_1(3).await;
                    player.damage(Functions::get_current_level(player, Skill::HITS().get().id().unwrap()) / 10);
                    player.teleport(467, 3674);
                    Functions::say_3(player, &null(), &arr!([s("Oooff!")])).await;
                }
            } else if obj.get_id() == ShiloVillageObjects::WELL_STACKED_ROCKS {
                if command.equals_ignore_case(&s("Investigate")) {
                    player.message(&s("Rocks that have been stacked uniformly."));
                } else if command.equals_ignore_case(&s("Search")) {
                    if player.get_quest_stage(ServerConstantsQuests::SHILO_VILLAGE) == -1 {
                        player.message(&s("This tomb entrance seems to be completely flooded."));
                        player.message(&s("A great sense of peace pervades in this area."));
                    } else if player.get_quest_stage(ServerConstantsQuests::SHILO_VILLAGE) >= 5 {
                        Functions::mes(&arr!([s("You investigate the rocks and find a dank,narrow crawl-way.")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("Do you want to crawl into this dank, dark, narrow,")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("possibly dangerous hole?")]));
                        Functions::delay_1(3).await;
                        let menu: i32 = Functions::multi(player, &arr!([s("Yes please, I can think of nothing nicer !"), s("No way could you get me to go in there !")])).await;
                        if menu == 0 {
                            player.message(&s("You contort your body and prepare to squirm, worm like, into the hole."));
                            if ShiloVillageUtils::succeed(player, 32) {
                                Functions::mes(&arr!([s("You struggle through the narrow crevice in the rocks")]));
                                Functions::delay_1(3).await;
                                player.teleport(471, 3658);
                                player.message(&s("and drop to your feet into a narrow underground corridor"));
                                if player.get_quest_stage(ServerConstantsQuests::SHILO_VILLAGE) == 5 {
                                    player.update_quest_stage(ServerConstantsQuests::SHILO_VILLAGE, 6);
                                }
                            } else {
                                Functions::mes(&arr!([s("You managed to get yourself stuck.")]));
                                Functions::delay_1(3).await;
                                Functions::mes(&arr!([s("You have to wrench yourself free to get out.")]));
                                Functions::delay_1(3).await;
                                Functions::mes(&arr!([s("You manage to pull yourself out, but hurt yourself in the process.")]));
                                Functions::delay_1(3).await;
                                player.damage(3);
                                Functions::delay_1(2).await;
                                player.damage(0);
                                player.message(&s("Maybe you'll have better luck next time?"));
                            }
                        } else if menu == 1 {
                            player.message(&s("You decide that the surface is the place for you!"));
                        }
                    } else {
                        player.message(&s("You find nothing of significance."));
                        player.message(&s("And it does look quite scarey."));
                    }
                }
            } else if obj.get_id() == ShiloVillageObjects::BRIDGE_BLOCKADE && command.equals_ignore_case(&s("Investigate")) {
                player.message(&s("Someone has put this here to prevent access to the other side."));
                player.message(&s("The remainder of the bridge looks even more rickety.."));
            } else if obj.get_id() == ShiloVillageObjects::PILE_OF_RUBBLE_TATTERED_SCROLL {
                Functions::mes(&arr!([s("You can see that there is something hidden behind some of the rocks.")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("Do you want to have a look?")]));
                Functions::delay_1(3).await;
                player.message(&s("It looks a bit dangerous because the ceiling doesn't look safe!"));
                let menu: i32 = Functions::multi(player, &arr!([s("Yes, I'll carefully move the rocks to see what's behind them."), s("No, I'll leave them, I don't like the look of that ceiling.")])).await;
                if menu == 0 {
                    if player.get_carried_items().has_catalog_id_2(ItemId::TATTERED_SCROLL.id(), &Optional::of(&Some(false))) {
                        player.message(&s("You see nothing here but an empty book case behind rocks."));
                    } else {
                        Functions::mes(&arr!([s("You start to slowly move the rocks to one side.")]));
                        Functions::delay_1(3).await;
                        if ShiloVillageUtils::succeed(player, 32) {
                            Functions::mes(&arr!([s("You carefully manage to remove enough rocks to see a book shelf.")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("You gingerly remove a delicate scroll from the shelf")]));
                            Functions::delay_1(3).await;
                            player.message(&s("and place it carefully in your inventory."));
                            Functions::give(player, ItemId::TATTERED_SCROLL.id(), 1);
                            if !player.get_cache().has_key(&s("obtained_shilo_info")) {
                                player.get_cache().store(&s("obtained_shilo_info"), Some(true));
                            }
                            player.inc_exp(Skill::AGILITY().get().id().unwrap(), 15, true);
                        } else {
                            Functions::mes(&arr!([s("You acidently knock some rocks and the ceiling starts to cave in.")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("Some rocks fall on you.")]));
                            Functions::delay_1(3).await;
                            player.damage(((Functions::get_current_level(player, Skill::HITS().get().id().unwrap()) as f64) * 0.1 + 1.0) as i32);
                            player.inc_exp(Skill::AGILITY().get().id().unwrap(), 5, true);
                        }
                    }
                } else if menu == 1 {
                    Functions::mes(&arr!([s("You decide to leave the rocks well alone.")]));
                    Functions::delay_1(3).await;
                    player.message(&s("The ceiling does look a little unsafe."));
                }
            } else if obj.get_id() == ShiloVillageObjects::ROTTEN_GALLOWS {
                if command.equals_ignore_case(&s("Look")) {
                    Functions::mes(&arr!([s("You take a look at the Gallows.")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("The gallows look pretty eerie.")]));
                    Functions::delay_1(3).await;
                    if player.get_carried_items().has_catalog_id_2(ItemId::ZADIMUS_CORPSE.id(), &Optional::of(&Some(false))) || player.get_quest_stage(ServerConstantsQuests::SHILO_VILLAGE) == -1 {
                        Functions::mes(&arr!([s("An empty noose swings eerily in the half light of the tomb.")]));
                        Functions::delay_1(3).await;
                    } else {
                        Functions::mes(&arr!([s("A grisly sight meets your eyes. A human corpse hangs from the noose.")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("His hands have been tied behind his back.")]));
                        Functions::delay_1(3).await;
                    }
                } else if command.equals_ignore_case(&s("Search")) {
                    Functions::mes(&arr!([s("You search the gallows.")]));
                    Functions::delay_1(3).await;
                    if player.get_carried_items().has_catalog_id_2(ItemId::ZADIMUS_CORPSE.id(), &Optional::of(&Some(false))) || player.get_quest_stage(ServerConstantsQuests::SHILO_VILLAGE) == -1 {
                        player.message(&s("The gallows look pretty eerie. You search but find nothing."));
                    } else {
                        Functions::mes(&arr!([s("You find a human corpse hanging in the noose.")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("It looks as if the corpse will be removed easily.")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("Would you like to remove the corpse from the noose?")]));
                        Functions::delay_1(3).await;
                        let menu: i32 = Functions::multi(player, &arr!([s("I don't think so it might animate and attack me!"), s("Yes, I may find something else on the corpse")])).await;
                        if menu == 0 {
                            Functions::mes(&arr!([s("You move away from the corpse quietly and slowly...")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("...you have an eerie feeling about this!")]));
                            Functions::delay_1(3).await;
                            Functions::say_3(player, &null(), &arr!([s("** Gulp! **")])).await;
                        } else if menu == 1 {
                            Functions::mes(&arr!([s("You gently support the frame of the skeleton and lift the skull through the noose.")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("You find an old sack and place the skeleton in this.")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("Maybe Trufitus can give you some tips on what to do with it.")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("You sense that there is a spirit that needs to be put to rest.")]));
                            Functions::delay_1(3).await;
                            Functions::give(player, ItemId::ZADIMUS_CORPSE.id(), 1);
                            if !player.get_cache().has_key(&s("obtained_shilo_info")) {
                                player.get_cache().store(&s("obtained_shilo_info"), Some(true));
                            }
                        }
                    }
                }
            } else if obj.get_id() == ShiloVillageObjects::CAVE_SACK {
                if player.get_carried_items().has_catalog_id_2(ItemId::CRUMPLED_SCROLL.id(), &Optional::of(&Some(false))) {
                    player.message(&s("You find nothing in the sacks."));
                } else {
                    player.message(&s("You find a tattatered, very ornate scroll."));
                    player.message(&s("Which you place carefully in your inventory."));
                    Functions::give(player, ItemId::CRUMPLED_SCROLL.id(), 1);
                    if !player.get_cache().has_key(&s("obtained_shilo_info")) {
                        player.get_cache().store(&s("obtained_shilo_info"), Some(true));
                    }
                }
            } else if obj.get_id() == ShiloVillageObjects::WET_ROCKS {
                Functions::mes(&arr!([s("You see a huge waterfall blocking your path.")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("The rocks look quite perilous but you could try scale them.")]));
                Functions::delay_1(3).await;
                player.message(&s("Or maybe you could use something to float through the waterfall?"));
                let m: i32 = Functions::multi(player, &arr!([s("Yes, I'll try to climb out"), s("No, thanks, I'll look for another exit.")])).await;
                if m == 0 {
                    Functions::mes(&arr!([s("You start searching for handholds in the slippery cave entrance...")]));
                    Functions::delay_1(3).await;
                    player.teleport(342, 3684);
                    if ShiloVillageUtils::succeed(player, 32) {
                        Functions::mes(&arr!([s("@red@*** YOU FALL ***")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("You slip into the water and get washed out through the waterfall!")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("You're pumelled as the thrashing water throws")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("you against the rocks...")]));
                        Functions::delay_1(3).await;
                        player.teleport(339, 808);
                        Functions::mes(&arr!([s("You are washed onto the waterfall river bank")]));
                        Functions::delay_1(3).await;
                        player.message(&s("barely alive!"));
                        player.damage(((Functions::get_current_level(player, Skill::HITS().get().id().unwrap()) as f64) * 0.2 + 4.0) as i32);
                        player.inc_exp(Skill::AGILITY().get().id().unwrap(), 5, true);
                    } else {
                        Functions::mes(&arr!([s("You manage to work your way along the slippery wall")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("and avoid falling into the water below.")]));
                        Functions::delay_1(3).await;
                        player.teleport(344, 808);
                        Functions::mes(&arr!([s("You make it out of the cave")]));
                        Functions::delay_1(3).await;
                        player.message(&s("and into the warmth of the jungle."));
                        player.inc_exp(Skill::AGILITY().get().id().unwrap(), 100, true);
                    }
                } else if m == 1 {
                    Functions::mes(&arr!([s("You decide to have another look around.")]));
                    Functions::delay_1(3).await;
                    player.message(&s("And see if you can find a better way to get out."));
                }
            } else if obj.get_id() == ShiloVillageObjects::SMASHED_TABLE {
                if command.equals_ignore_case(&s("Examine")) {
                    Functions::mes(&arr!([s("This table might be useful...")]));
                    Functions::delay_1(3).await;
                    player.message(&s("with some adjustment"));
                } else if command.equals_ignore_case(&s("Craft")) {
                    Functions::mes(&arr!([s("You may be able to turn this delapidated table into ")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("something that could help you to get out of this place.")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("What would you like to try and turn this table into?")]));
                    Functions::delay_1(3).await;
                    let sub: i32 = Functions::multi(player, &arr!([s("A ladder"), s("A crude raft"), s("A pole vault")])).await;
                    if sub == 0 {
                        Functions::mes(&arr!([s("Your experience in crafting tells you that")]));
                        Functions::delay_1(3).await;
                        player.message(&s("there isn't enough wood to complete this task."));
                    } else if sub == 1 {
                        Functions::mes(&arr!([s("You see that this table already looks very sea worthy")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("it takes virtually no time at all to help fix it into.")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("a crude raft.")]));
                        Functions::delay_1(3).await;
                        let raft_one: GameObject = GameObject::new_5(&player.get_world(), &Point::location(353, 3669), 698, 0, 0);
                        Functions::addloc(&raft_one);
                        player.teleport(353, 3669);
                        Functions::mes(&arr!([s("You place it carefully on the water!")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("You board the raft!")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("You push off!")]));
                        Functions::delay_1(3).await;
                        Functions::delloc(&raft_one);
                        let raft_two: GameObject = GameObject::new_5(&player.get_world(), &Point::location(357, 3673), 698, 0, 0);
                        Functions::addloc(&raft_two);
                        player.teleport(357, 3673);
                        Functions::say_3(player, &null(), &arr!([s("Weeeeeeee!")])).await;
                        Functions::delay().await;
                        Functions::delloc(&raft_two);
                        let raft_three: GameObject = GameObject::new_5(&player.get_world(), &Point::location(356, 3678), 698, 0, 0);
                        Functions::addloc(&raft_three);
                        player.teleport(356, 3678);
                        Functions::delay_1(2).await;
                        Functions::delloc(&raft_three);
                        let raft_four: GameObject = GameObject::new_5(&player.get_world(), &Point::location(353, 3682), 698, 0, 0);
                        Functions::addloc(&raft_four);
                        player.teleport(353, 3682);
                        Functions::say_3(player, &null(), &arr!([s("Weeeeeeee!")])).await;
                        Functions::delay().await;
                        Functions::delloc(&raft_four);
                        let raft_five: GameObject = GameObject::new_5(&player.get_world(), &Point::location(349, 3685), 698, 0, 0);
                        Functions::addloc(&raft_five);
                        player.teleport(349, 3685);
                        Functions::delay().await;
                        Functions::delloc(&raft_five);
                        let raft_six: GameObject = GameObject::new_5(&player.get_world(), &Point::location(345, 3686), 698, 0, 0);
                        Functions::addloc(&raft_six);
                        player.teleport(345, 3686);
                        player.message(&s("You come to a huge waterfall..."));
                        Functions::say_3(player, &null(), &arr!([s("* Oh oh! *")])).await;
                        Functions::delay().await;
                        Functions::delloc(&raft_six);
                        let raft_final: GameObject = GameObject::new_5(&player.get_world(), &Point::location(341, 3686), 698, 0, 0);
                        Functions::addloc(&raft_final);
                        player.teleport(341, 3686);
                        Functions::mes(&arr!([s("...and plough through it!")]));
                        Functions::delloc(&raft_final);
                        player.message(&s("The raft soon breaks up."));
                        Functions::delay().await;
                        player.teleport(341, 810);
                    } else if sub == 2 {
                        Functions::mes(&arr!([s("You happily start hacking away at the table")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("But realise that you won't have enough woood to properly finish the item off!")]));
                        Functions::delay_1(3).await;
                        Functions::say_3(player, &null(), &arr!([s("Oops! Not enough wood left to do anything else with the table!")])).await;
                        Functions::mes(&arr!([s("There isn't enough wood left in this table to make anything!")]));
                        Functions::delay_1(3).await;
                    }
                }
            } else if obj.get_id() == ShiloVillageObjects::PILE_OF_RUBBLE {
                Functions::mes(&arr!([s("You can see that there is a narrow gap through into darkness.")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("You could try to wriggle through and see where it takes you.")]));
                Functions::delay_1(3).await;
                let menu: i32 = Functions::multi(player, &arr!([s("Yes, I'll wriggle through."), s("No, I'll stay here.")])).await;
                if menu == 0 {
                    player.message(&s("You manage to wriggle through the rubble"));
                    if obj.get_x() == 348 && obj.get_y() == 3708 {
                        player.teleport(356, 3667);
                    } else if obj.get_x() == 357 && obj.get_y() == 3668 {
                        player.teleport(347, 3709);
                    }
                    player.inc_exp(Skill::AGILITY().get().id().unwrap(), 10, true);
                } else if menu == 1 {
                    player.message(&s("You decide to stay where you are"));
                }
            } else if obj.get_id() == ShiloVillageObjects::BUMPY_DIRT {
                if player.get_quest_stage(ServerConstantsQuests::SHILO_VILLAGE) == -1 {
                    player.message(&s("The entrance seems to have caved in."));
                } else if player.get_quest_stage(ServerConstantsQuests::SHILO_VILLAGE) >= 2 {
                    if player.get_cache().has_key(&s("SV_DIG_BUMP")) {
                        Functions::mes(&arr!([s("You see a small fissure in the granite")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("that you might just be able to crawl through.")]));
                        Functions::delay_1(3).await;
                        if !player.get_carried_items().has_catalog_id_2(ItemId::LIT_CANDLE.id(), &Optional::of(&Some(false))) && !player.get_cache().has_key(&s("SV_DIG_LIT")) {
                            player.message(&s("It's very dark beyond the fissure."));
                        }
                        ShiloVillageUtils::bumpy_dirt_holder(player).await;
                        return;
                    }
                    if command.equals_ignore_case(&s("Look")) {
                        player.message(&s("It looks as if something is buried here."));
                    } else if command.equals_ignore_case(&s("Search")) {
                        Functions::mes(&arr!([s("It looks as if something is buried here.")]));
                        Functions::delay_1(3).await;
                        player.message(&s("It looks quite big, you may need some tools to excavate further."));
                    }
                } else {
                    player.message(&s("It just looks like some bumpy ground"));
                }
            } else if obj.get_id() == ShiloVillageObjects::SPEC_STONE {
                if command.equals_ignore_case(&s("Look Closer")) {
                    player.message(&s("This stone seems to have strange markings on it"));
                } else if command.equals_ignore_case(&s("Investigate")) {
                    Functions::mes(&arr!([s("This stone seems to have strange markings on it")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("Maybe Trufitus can decipher them.")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("The stone is too heavy to carry")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("But the letters stand proud on a plaque")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("Maybe you could seperate the plaque from the rock?")]));
                    Functions::delay_1(3).await;
                }
            }
        })
    }
    pub fn block_use_loc(&self, player: &Player, obj: &GameObject, item: &Item) -> bool {
        return obj.get_id() == ShiloVillageObjects::BUMPY_DIRT && item.get_catalog_id() == ItemId::SPADE.id() || obj.get_id() == ShiloVillageObjects::BUMPY_DIRT && item.get_catalog_id() == ItemId::LIT_CANDLE.id() || obj.get_id() == ShiloVillageObjects::BUMPY_DIRT && item.get_catalog_id() == ItemId::ROPE.id() || obj.get_id() == ShiloVillageObjects::HILLSIDE_ENTRANCE && item.get_catalog_id() == ItemId::BONE_SHARD.id() || obj.get_id() == ShiloVillageObjects::HILLSIDE_ENTRANCE && item.get_catalog_id() == ItemId::BONE_KEY.id() || obj.get_id() == ShiloVillageObjects::RASH_EXIT_DOOR && item.get_catalog_id() == ItemId::BONE_KEY.id() || obj.get_id() == ShiloVillageObjects::TOMB_DOORS && item.get_catalog_id() == ItemId::BONES.id() || obj.get_id() == ShiloVillageObjects::SPEC_STONE && item.get_catalog_id() == ItemId::CHISEL.id();
    }
    pub fn on_use_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == ShiloVillageObjects::TOMB_DOORS && item.get_catalog_id() == ItemId::BONES.id() {
                if !Functions::ifheld_3(player, ItemId::BONES.id(), 3) {
                    player.message(&s("You do not have enough bones for all the recesses."));
                } else {
                    for i in 0..3 {
                        player.get_carried_items().remove(&Item::new(ItemId::BONES.id()));
                    }
                    Functions::mes(&arr!([s("You fit the bones into the reccesses of the door.")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("The door seems to change slightly.")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("Two depictions of skeletal warriors turn their heads towards you.")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("They are alive!")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("The Skeletons wrench themselves free of the door.")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("Stepping out of the door, with grinning teeth they push the huge doors open.")]));
                    Functions::delay_1(3).await;
                    Functions::changeloc_3(obj, 800, 497);
                    player.teleport(377, 3631);
                    if !player.get_cache().has_key(&s("tomb_door_shilo")) {
                        player.get_cache().store(&s("tomb_door_shilo"), Some(true));
                    }
                }
            } else if obj.get_id() == ShiloVillageObjects::RASH_EXIT_DOOR && item.get_catalog_id() == ItemId::BONE_KEY.id() {
                if !player.get_carried_items().get_equipment().has_equipped(ItemId::BEADS_OF_THE_DEAD.id()) {
                    Functions::mes(&arr!([s("@red@You feel invisible hands starting to choke you...")]));
                    Functions::delay_1(3).await;
                    player.damage(Functions::get_current_level(player, Skill::HITS().get().id().unwrap()) / 2);
                }
                Functions::mes(&arr!([s("You insert the key into the lock and it merges with the door.")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("The doors creak open revealing bright day light.")]));
                Functions::delay_1(3).await;
                player.message(&s("You walk outside into the warmth of the Jungle heat."));
                player.teleport(350, 782);
                if player.get_cache().has_key(&s("tomb_door_shilo")) {
                    player.get_cache().remove(&s("tomb_door_shilo"));
                }
            } else if obj.get_id() == ShiloVillageObjects::HILLSIDE_ENTRANCE && item.get_catalog_id() == ItemId::BONE_KEY.id() {
                Functions::mes(&arr!([s("You try the key with the lock.")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("As soon as you push the key into the lock.")]));
                Functions::delay_1(3).await;
                Functions::display_teleport_bubble(player, 350, 782, true);
                Functions::delay_1(2).await;
                player.message(&s("A shimmering light dances over the doors, before you can blink, the doors creak open."));
                player.teleport(348, 3611);
                Functions::delay().await;
                Functions::mes(&arr!([s("You feel a strange force pulling you inside.")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("The doors close behind you with the sound of crunching bone.")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("Before you stretches a winding tunnel blocked by an ancient gate.")]));
                Functions::delay_1(3).await;
                if player.get_quest_stage(ServerConstantsQuests::SHILO_VILLAGE) == 7 {
                    player.update_quest_stage(ServerConstantsQuests::SHILO_VILLAGE, 8);
                }
            } else if obj.get_id() == ShiloVillageObjects::HILLSIDE_ENTRANCE && item.get_catalog_id() == ItemId::BONE_SHARD.id() {
                Functions::mes(&arr!([s("You try to use the bone shard on the lock.")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("Although it isabout the right size,")]));
                Functions::delay_1(3).await;
                player.message(&s("you find that it just doesn't fit the delicate lock mechanism."));
            } else if obj.get_id() == ShiloVillageObjects::BUMPY_DIRT && item.get_catalog_id() == ItemId::ROPE.id() {
                if player.get_quest_stage(ServerConstantsQuests::SHILO_VILLAGE) == -1 {
                    player.message(&s("The entrance seems to have caved in."));
                } else if player.get_quest_stage(ServerConstantsQuests::SHILO_VILLAGE) >= 2 {
                    if !player.get_cache().has_key(&s("SV_DIG_LIT")) {
                        player.message(&s("It's too dark to see where to attach it."));
                    } else if !player.get_cache().has_key(&s("SV_DIG_ROPE")) {
                        Functions::mes(&arr!([s("You see where to attach the rope very clearly.")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("You secure it well.")]));
                        Functions::delay_1(3).await;
                        player.message(&s("A rope is already secured there"));
                        player.get_cache().store(&s("SV_DIG_ROPE"), Some(true));
                        player.get_carried_items().remove(&Item::new(ItemId::ROPE.id()));
                    } else {
                        player.message(&s("A rope is already secured there"));
                    }
                } else {
                    player.message(&s("Nothing interesting happens"));
                }
            } else if obj.get_id() == ShiloVillageObjects::BUMPY_DIRT && item.get_catalog_id() == ItemId::LIT_CANDLE.id() {
                if player.get_quest_stage(ServerConstantsQuests::SHILO_VILLAGE) == -1 {
                    player.message(&s("The entrance seems to have caved in."));
                } else if player.get_quest_stage(ServerConstantsQuests::SHILO_VILLAGE) >= 2 {
                    if !player.get_cache().has_key(&s("SV_DIG_LIT")) {
                        Functions::mes(&arr!([s("You hold the candle to the fissure and see that")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("there is quite a large drop after you get through the hole.")]));
                        Functions::delay_1(3).await;
                        if !player.get_carried_items().has_catalog_id_2(ItemId::ROPE.id(), &Optional::of(&Some(false))) {
                            player.message(&s("It's a pity you don't have some rope"));
                        } else {
                            player.message(&s("Some rope might help here"));
                        }
                        player.get_cache().store(&s("SV_DIG_LIT"), Some(true));
                        player.get_carried_items().remove(&Item::new(ItemId::LIT_CANDLE.id()));
                    } else {
                        player.message(&s("The spot is already lit"));
                    }
                } else {
                    player.message(&s("Nothing interesting happens"));
                }
            } else if obj.get_id() == ShiloVillageObjects::BUMPY_DIRT && item.get_catalog_id() == ItemId::SPADE.id() {
                if player.get_quest_stage(ServerConstantsQuests::SHILO_VILLAGE) == -1 {
                    player.message(&s("The entrance seems to have caved in."));
                } else if player.get_quest_stage(ServerConstantsQuests::SHILO_VILLAGE) >= 2 {
                    if !player.get_cache().has_key(&s("SV_DIG_BUMP")) {
                        Functions::mes(&arr!([s("You dig a small hole and almost immediately hit granite")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("You excavate the hole a bit more and see that there is a small fissure")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("that you might just be able to crawl through.")]));
                        Functions::delay_1(3).await;
                        if !player.get_carried_items().has_catalog_id_2(ItemId::LIT_CANDLE.id(), &Optional::of(&Some(false))) && !player.get_cache().has_key(&s("SV_DIG_LIT")) {
                            player.message(&s("It's very dark beyond the fissure."));
                        }
                        player.get_cache().store(&s("SV_DIG_BUMP"), Some(true));
                        ShiloVillageUtils::bumpy_dirt_holder(player).await;
                    } else {
                        player.message(&s("You have already excavated this area."));
                        player.message(&s("Your spade clangs against the granite"));
                    }
                } else {
                    Functions::mes(&arr!([s("You start digging...")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("But without knowing what you're digging for...")]));
                    Functions::delay_1(3).await;
                    player.message(&s("you decide to give up."));
                }
            } else if obj.get_id() == ShiloVillageObjects::SPEC_STONE && item.get_catalog_id() == ItemId::CHISEL.id() {
                Functions::mes(&arr!([s("You cleanly cut the plaque of letters away from the rock.")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("You place it carefully into your inventory.")]));
                Functions::delay_1(3).await;
                Functions::give(player, ItemId::STONE_PLAQUE.id(), 1);
                player.inc_exp(Skill::CRAFTING().get().id().unwrap(), 10, true);
            }
        })
    }
}
