// Translated from com.openrsc.server.plugins.authentic.skills.mining.Mining by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Mining(MiningFields): Obj, "com.openrsc.server.plugins.authentic.skills.mining.Mining" [OpLocTrigger, UseLocTrigger] {
    }
    methods {
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, object, command| Mining::of(this).on_op_loc(player, object, command);
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| Mining::of(this).block_op_loc(player, obj, command);
        USE_LOC_TRIGGER_ON_USE_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Item) -> Later<'b, ()> = |this, player, object, item| Mining::of(this).on_use_loc(player, object, item);
        USE_LOC_TRIGGER_BLOCK_USE_LOC: fn(&Obj, &Player, &GameObject, &Item) -> bool = |this, player, obj, item| Mining::of(this).block_use_loc(player, obj, item);
    }
}

impl Mining {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn get_axe(player: &Player) -> i32 {
        let lvl: i32 = player.get_skills().get_level(Skill::MINING().get().id().unwrap());
        {
            let mut i: i32 = 0;
            while i < Formulae::miningAxeIDs().get().len() {
                if player.get_carried_items().get_equipment().has_catalog_id(Formulae::miningAxeIDs().get().at(i)) {
                    return Formulae::miningAxeIDs().get().at(i);
                }
                if player.get_carried_items().get_inventory().count_id_2(Formulae::miningAxeIDs().get().at(i), &Optional::of(&Some(false))) > 0 {
                    if lvl >= Formulae::miningAxeLvls().get().at(i) {
                        return Formulae::miningAxeIDs().get().at(i);
                    }
                }
                i += 1;
            }
        }
        return -1;
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, object: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if (command.equals(&s("mine")) || command.equals(&s("prospect"))) && object.get_id() != 588 && object.get_id() != 1227 {
                self.handle_mining_entry(player, object, command).await;
            }
        })
    }
    pub fn handle_mining_entry<'a>(&'a self, player: &'a Player, object: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if object.get_id() == 269 {
                if command.equals_ignore_case(&s("mine")) {
                    if player.get_carried_items().has_catalog_id_2(Mining::get_axe(player), &Optional::of(&Some(false))) {
                        if Functions::get_current_level(player, Skill::MINING().get().id().unwrap()) >= 50 {
                            player.message(&s("you manage to dig a way through the rockslide"));
                            if player.get_x() <= 425 {
                                player.teleport(428, 438);
                            } else {
                                player.teleport(425, 438);
                            }
                        } else {
                            player.player_server_message(MessageType::QUEST, &s("You need a mining level of 50 to clear the rockslide"));
                        }
                    } else {
                        player.player_server_message(MessageType::QUEST, &s("you need a pickaxe to clear the rockslide"));
                    }
                } else if command.equals_ignore_case(&s("prospect")) {
                    player.player_server_message(MessageType::QUEST, &s("these rocks contain nothing interesting"));
                    player.player_server_message(MessageType::QUEST, &s("they are just in the way"));
                }
            } else if object.get_id() == 770 {
                if player.get_carried_items().has_catalog_id_2(Mining::get_axe(player), &Optional::of(&Some(false))) {
                    Functions::mes(&arr!([s("you mine the rock")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("and break of several large chunks")]));
                    Functions::delay_1(3).await;
                    Functions::give(player, ItemId::ROCKS.id(), 1);
                } else {
                    player.message(&s("you need a pickaxe to mine this rock"));
                }
            } else if object.get_id() == 1026 {
                if command.equals_ignore_case(&s("mine")) {
                    if player.get_quest_stage(ServerConstantsQuests::WATCHTOWER) == 9 {
                        if !player.get_carried_items().has_catalog_id_2(Mining::get_axe(player), &Optional::of(&Some(false))) {
                            player.player_server_message(MessageType::QUEST, &s("You need a pickaxe to mine the rock"));
                            return;
                        }
                        if Functions::get_current_level(player, Skill::MINING().get().id().unwrap()) < 40 {
                            player.player_server_message(MessageType::QUEST, &s("You need a mining level of 40 to mine this crystal out"));
                            return;
                        }
                        if player.get_carried_items().has_catalog_id_2(ItemId::POWERING_CRYSTAL4.id(), &Optional::<Option<bool>>::empty()) {
                            Functions::say_3(player, &null(), &arr!([s("I already have this crystal"), s("There is no benefit to getting another")])).await;
                            return;
                        }
                        player.play_sound(&s("mine"));
                        Functions::thinkbubble(&Item::new(ItemId::BRONZE_PICKAXE.id()));
                        player.message(&s("You have a swing at the rock!"));
                        player.player_server_message(MessageType::QUEST, &s("You swing your pick at the rock..."));
                        player.message(&s("A crack appears in the rock and you prize a crystal out"));
                        Functions::give(player, ItemId::POWERING_CRYSTAL4.id(), 1);
                    } else {
                        Functions::say_3(player, &null(), &arr!([s("I can't touch it..."), s("Perhaps it is linked with the shaman some way ?")])).await;
                    }
                } else if command.equals_ignore_case(&s("prospect")) {
                    player.play_sound(&s("prospect"));
                    player.player_server_message(MessageType::QUEST, &s("You examine the rock for ores..."));
                    player.player_server_message(MessageType::QUEST, &s("This rock contains a crystal!"));
                }
            } else {
                self.handle_mining(object, player, player.f().click.get()).await;
            }
        })
    }
    pub fn handle_mining<'a>(&'a self, rock: &'a GameObject, player: &'a Player, click: i32) -> Later<'a, ()> {
        Box::pin(async move {
            if !player.within_range_gameobject_int(rock, 1) {
                return;
            }
            let def: ObjectMiningDef = player.get_world().get_server().get_entity_handler().get_object_mining_def(rock.get_id());
            let axe_id: i32 = Mining::get_axe(player);
            let mut repeat: i32 = 1;
            let mine_lvl: i32 = player.get_skills().get_level(Skill::MINING().get().id().unwrap());
            let mine_xp: i32 = player.get_skills().get_experience(Skill::MINING().get().id().unwrap());
            let mut reqlvl: i32 = 1;
            match ItemId::get_by_id(Some(axe_id)).checked() {
                ItemId::IRON_PICKAXE => {
                    repeat = 2;
                }
                ItemId::STEEL_PICKAXE => {
                    repeat = 3;
                    reqlvl = 6;
                }
                ItemId::MITHRIL_PICKAXE => {
                    repeat = 5;
                    reqlvl = 21;
                }
                ItemId::ADAMANTITE_PICKAXE => {
                    repeat = 8;
                    reqlvl = 31;
                }
                ItemId::RUNE_PICKAXE => {
                    repeat = 12;
                    reqlvl = 41;
                }
                _ => {}
            }
            if player.f().click.get() == 1 {
                player.play_sound(&s("prospect"));
                player.player_server_message(MessageType::QUEST, &s("You examine the rock for ores..."));
                Functions::delay_1(3).await;
                if rock.get_id() == 496 {
                    Functions::mes(&arr!([cat!("This rock contains ", Item::new(def.get_ore_id()).get_def(&player.get_world()).get_name()), s("Sometimes you won't find the ore but trying again may find it"), s("If a rock contains a high level ore"), s("You will not find it until you increase your mining level")]));
                    if player.get_cache().has_key(&s("tutorial")) && player.get_cache().get_int(&s("tutorial")) == 49 {
                        player.get_cache().set(&s("tutorial"), 50);
                    }
                } else {
                    if def.is_null() || def.get_respawn_time() < 1 {
                        player.player_server_message(MessageType::QUEST, &s("You fail to find anything interesting"));
                    } else {
                        player.player_server_message(MessageType::QUEST, &cat!("This rock contains ", Item::new(def.get_ore_id()).get_def(&player.get_world()).get_name()));
                    }
                }
                return;
            }
            if axe_id < 0 || reqlvl > mine_lvl {
                Functions::mes(&arr!([s("You need a pickaxe to mine this rock")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("You do not have a pickaxe which you have the mining level to use")]));
                Functions::delay_1(3).await;
                return;
            }
            if player.f().click.get() == 0 && (def.is_null() || def.get_respawn_time() < 1 && rock.get_id() != 496 || def.get_ore_id() == 315 && player.get_quest_stage(ServerConstantsQuests::FAMILY_CREST) < 6) {
                player.play_sound(&s("mine"));
                let pick_bubble_id: i32 = if player.get_client_limitations().f().supports_typed_pickaxes.get() { ItemId::IRON_PICKAXE.id() } else { ItemId::BRONZE_PICKAXE.id() };
                Functions::thinkbubble(&Item::new(pick_bubble_id));
                player.player_server_message(MessageType::QUEST, &s("You swing your pick at the rock..."));
                Functions::delay_1(3).await;
                player.player_server_message(MessageType::QUEST, &s("There is currently no ore available in this rock"));
                return;
            }
            if player.get_fatigue() >= 150000 {
                Functions::thinkbubble(&Item::new(axe_id));
                player.player_server_message(MessageType::QUEST, &s("You are too tired to mine this rock"));
                return;
            }
            if rock.get_id() == 496 && mine_xp >= 210 {
                player.message(&s("Thats enough mining for now"));
                return;
            }
            Functions::startbatch(repeat);
            self.batch_mining(player, rock, &def, axe_id, mine_lvl).await;
        })
    }
    pub fn batch_mining<'a>(&'a self, player: &'a Player, rock: &'a GameObject, def: &'a ObjectMiningDef, axe_id: i32, mine_lvl: i32) -> Later<'a, ()> {
        Box::pin(async move {
            player.play_sound(&s("mine"));
            let pick_bubble_id: i32 = if player.get_client_limitations().f().supports_typed_pickaxes.get() { ItemId::IRON_PICKAXE.id() } else { ItemId::BRONZE_PICKAXE.id() };
            Functions::thinkbubble(&Item::new(pick_bubble_id));
            player.player_server_message(MessageType::QUEST, &s("You swing your pick at the rock..."));
            Functions::delay_1(3).await;
            let ore: Item = Item::new(def.get_ore_id());
            if player.get_fatigue() >= 150000 {
                Functions::thinkbubble(&Item::new(axe_id));
                player.player_server_message(MessageType::QUEST, &s("You are too tired to mine this rock"));
                return;
            }
            if self.get_ore(def, player.get_skills().get_level(Skill::MINING().get().id().unwrap()), axe_id) && mine_lvl >= def.get_req_level() {
                if DataConversions::random(1, 200) <= (if player.get_carried_items().get_equipment().has_equipped(ItemId::CHARGED_DRAGONSTONE_AMULET.id()) { 2 } else { 1 }) {
                    player.play_sound(&s("foundgem"));
                    let gem: Item = Item::new_int_int(self.get_gem(), 1);
                    player.get_carried_items().get_inventory().add(&gem);
                    player.player_server_message(MessageType::QUEST, &cat!("You just found a", gem.get_def(&player.get_world()).get_name().to_lower_case().replace_all(&s("uncut"), &s("")), "!"));
                    return;
                } else {
                    let obj: GameObject = player.get_view_area().get_game_object_3(rock.get_id(), rock.get_x(), rock.get_y());
                    if SkillCapes::should_activate(player, ItemId::MINING_CAPE) {
                        Functions::thinkbubble(&Item::new_int_int(ItemId::MINING_CAPE.id(), 1));
                        player.player_server_message(MessageType::QUEST, &cat!("You manage to obtain two ", ore.get_def(&player.get_world()).get_name().to_lower_case()));
                        if ore.get_catalog_id() == ItemId::CLAY.id() && EnchantedCrowns::should_activate(player, ItemId::CROWN_OF_DEW) {
                            player.player_server_message(MessageType::QUEST, &s("Your crown shines and the clay softens"));
                            Functions::give(player, ItemId::SOFT_CLAY.id(), 1);
                            EnchantedCrowns::use_charge(player, ItemId::CROWN_OF_DEW);
                        } else {
                            Functions::give(player, ore.get_catalog_id(), 1);
                        }
                        player.inc_exp(Skill::MINING().get().id().unwrap(), def.get_exp() * 2, true);
                        Functions::give(player, ore.get_catalog_id(), 1);
                    } else {
                        if ore.get_catalog_id() == ItemId::CLAY.id() && EnchantedCrowns::should_activate(player, ItemId::CROWN_OF_DEW) {
                            player.player_server_message(MessageType::QUEST, &s("Your crown shines and the clay softens"));
                            player.get_carried_items().get_inventory().add(&Item::new_int_int(ItemId::SOFT_CLAY.id(), 1));
                            EnchantedCrowns::use_charge(player, ItemId::CROWN_OF_DEW);
                        } else {
                            player.get_carried_items().get_inventory().add(&ore);
                        }
                        player.player_server_message(MessageType::QUEST, &cat!("You manage to obtain some ", ore.get_def(&player.get_world()).get_name().to_lower_case()));
                        player.inc_exp(Skill::MINING().get().id().unwrap(), def.get_exp(), true);
                        if EnchantedCrowns::should_activate(player, ItemId::CROWN_OF_THE_ITEMS) {
                            player.player_server_message(MessageType::QUEST, &s("Your crown shines and an extra item appears on the ground"));
                            player.get_world().register_item_2(&GroundItem::new_6(&player.get_world(), ore.get_catalog_id(), player.get_x(), player.get_y(), 1, player), 640 * 50);
                            EnchantedCrowns::use_charge(player, ItemId::CROWN_OF_THE_ITEMS);
                        }
                    }
                    if rock.get_id() == 496 && player.get_cache().has_key(&s("tutorial")) && player.get_cache().get_int(&s("tutorial")) == 51 {
                        player.get_cache().set(&s("tutorial"), 52);
                    }
                    if def.get_respawn_time() > 0 {
                        Functions::changeloc_3(rock, def.get_respawn_time() * 1000, SceneryId::ROCK_GENERIC.id());
                    }
                    return;
                }
            } else {
                if rock.get_id() == 496 {
                    player.player_server_message(MessageType::QUEST, &s("You fail to make any real impact on the rock"));
                } else {
                    player.player_server_message(MessageType::QUEST, &s("You only succeed in scratching the rock"));
                    if !Functions::isbatchcomplete() {
                        let check_obj: GameObject = player.get_view_area().get_game_object_3(rock.get_id(), rock.get_x(), rock.get_y());
                        if check_obj.is_null() {
                            return;
                        }
                    }
                }
            }
            let obj: GameObject = player.get_view_area().get_game_object_3(rock.get_id(), rock.get_x(), rock.get_y());
            if obj.is_null() {
                Functions::stopbatch();
                return;
            }
            Functions::updatebatch();
            let custom_batch: bool = false;
            if !Functions::isbatchcomplete() {
                if !custom_batch || !Functions::ifinterrupted() {
                    self.batch_mining(player, rock, def, axe_id, mine_lvl).await;
                }
            }
        })
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        return (command.equals(&s("mine")) || command.equals(&s("prospect"))) && obj.get_id() != 588 && obj.get_id() != 1227;
    }
    pub fn get_gem(&self) -> i32 {
        let rand: i32 = DataConversions::random(0, 100);
        if rand < 10 {
            return ItemId::UNCUT_DIAMOND.id();
        } else if rand < 30 {
            return ItemId::UNCUT_RUBY.id();
        } else if rand < 60 {
            return ItemId::UNCUT_EMERALD.id();
        } else {
            return ItemId::UNCUT_SAPPHIRE.id();
        }
        unreachable!()
    }
    pub fn calc_axe_bonus(&self, axe_id: i32) -> i32 {
        return 0;
    }
    pub fn get_ore(&self, def: &ObjectMiningDef, mining_level: i32, axe_id: i32) -> bool {
        return Formulae::calc_gathering_successful_legacy_3(def.get_req_level(), mining_level, self.calc_axe_bonus(axe_id));
    }
    pub fn on_use_loc<'a>(&'a self, player: &'a Player, object: &'a GameObject, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            let def: GameObjectDef = player.get_world().get_server().get_entity_handler().get_game_object_def(object.get_id());
            if Functions::in_array(item.get_catalog_id(), &Formulae::miningAxeIDs().get()) && !player.get_client_limitations().f().supports_click_mine.get() && !def.is_null() && def.f().command1.get().equals_ignore_case(&s("mine")) && object.get_id() != 588 && object.get_id() != 1227 {
                player.f().click.set(0);
                self.handle_mining_entry(player, object, &s("mine")).await;
            }
        })
    }
    pub fn block_use_loc(&self, player: &Player, obj: &GameObject, item: &Item) -> bool {
        let def: GameObjectDef = player.get_world().get_server().get_entity_handler().get_game_object_def(obj.get_id());
        return Functions::in_array(item.get_catalog_id(), &Formulae::miningAxeIDs().get()) && !player.get_client_limitations().f().supports_click_mine.get() && !def.is_null() && def.f().command1.get().equals_ignore_case(&s("mine")) && obj.get_id() != 588 && obj.get_id() != 1227;
    }
}
