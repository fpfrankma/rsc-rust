// Translated from com.openrsc.server.plugins.authentic.skills.herblaw.Herblaw by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Herblaw(HerblawFields): Obj, "com.openrsc.server.plugins.authentic.skills.herblaw.Herblaw" [OpInvTrigger, UseInvTrigger] {
        low: i32,
        high: i32,
        oil_per_fish: Map<Option<i32>, Array<i32>>,
    }
    methods {
        OP_INV_TRIGGER_ON_OP_INV: for<'b> fn(&'b Obj, &'b Player, Option<i32>, &'b Item, &'b Str) -> Later<'b, ()> = |this, player, inv_index, item, command| Herblaw::of(this).on_op_inv(player, inv_index, item, command);
        OP_INV_TRIGGER_BLOCK_OP_INV: fn(&Obj, &Player, Option<i32>, &Item, &Str) -> bool = |this, player, inv_index, item, command| Herblaw::of(this).block_op_inv(player, inv_index, item, command);
        USE_INV_TRIGGER_ON_USE_INV: for<'b> fn(&'b Obj, &'b Player, Option<i32>, &'b Item, &'b Item) -> Later<'b, ()> = |this, player, inv_index, item, used_with| Herblaw::of(this).on_use_inv(player, inv_index, item, used_with);
        USE_INV_TRIGGER_BLOCK_USE_INV: fn(&Obj, &Player, Option<i32>, &Item, &Item) -> bool = |this, player, inv_index, item, used_with| Herblaw::of(this).block_use_inv(player, inv_index, item, used_with);
    }
}

impl Herblaw {
    #[allow(non_snake_case)]
    pub fn unidentifiedHerbs() -> &'static Field<Array<i32>> {
        static_field!(Array<i32> = arr!([ItemId::UNIDENTIFIED_GUAM_LEAF.id(), ItemId::UNIDENTIFIED_MARRENTILL.id(), ItemId::UNIDENTIFIED_TARROMIN.id(), ItemId::UNIDENTIFIED_HARRALANDER.id(), ItemId::UNIDENTIFIED_RANARR_WEED.id(), ItemId::UNIDENTIFIED_IRIT_LEAF.id(), ItemId::UNIDENTIFIED_AVANTOE.id(), ItemId::UNIDENTIFIED_KWUARM.id(), ItemId::UNIDENTIFIED_CADANTINE.id(), ItemId::UNIDENTIFIED_DWARF_WEED.id(), ItemId::UNIDENTIFIED_TORSTOL.id(), ItemId::UNIDENTIFIED_SNAKE_WEED.id(), ItemId::UNIDENTIFIED_ARDRIGAL.id(), ItemId::UNIDENTIFIED_SITO_FOIL.id(), ItemId::UNIDENTIFIED_VOLENCIA_MOSS.id(), ItemId::UNIDENTIFIED_ROGUES_PURSE.id()]))
    }
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        self.f().low.set(0);
        self.f().high.set(1);
        self.f().oil_per_fish.set({
            let it = Map::<Option<i32>, Array<i32>>::new();
            it.put(&Some(ItemId::RAW_TROUT.id()), &arr!([0, 1]));
            it.put(&Some(ItemId::RAW_COD.id()), &arr!([1, 1]));
            it.put(&Some(ItemId::RAW_PIKE.id()), &arr!([1, 1]));
            it.put(&Some(ItemId::RAW_SALMON.id()), &arr!([1, 1]));
            it.put(&Some(ItemId::RAW_TUNA.id()), &arr!([1, 2]));
            it.put(&Some(ItemId::RAW_LOBSTER.id()), &arr!([1, 2]));
            it.put(&Some(ItemId::RAW_BASS.id()), &arr!([1, 3]));
            it.put(&Some(ItemId::RAW_SWORDFISH.id()), &arr!([1, 3]));
            it.put(&Some(ItemId::RAW_SHARK.id()), &arr!([2, 3]));
            it.put(&Some(ItemId::RAW_SEA_TURTLE.id()), &arr!([4, 4]));
            it.put(&Some(ItemId::RAW_MANTA_RAY.id()), &arr!([4, 4]));
            it.put(&Some(ItemId::TUNA.id()), &arr!([0, 1]));
            it.put(&Some(ItemId::LOBSTER.id()), &arr!([0, 1]));
            it.put(&Some(ItemId::BASS.id()), &arr!([0, 1]));
            it.put(&Some(ItemId::SWORDFISH.id()), &arr!([0, 1]));
            it.put(&Some(ItemId::SHARK.id()), &arr!([1, 1]));
            it.put(&Some(ItemId::SEA_TURTLE.id()), &arr!([2, 2]));
            it.put(&Some(ItemId::MANTA_RAY.id()), &arr!([2, 2]));
            it
        });
    }
    pub fn on_op_inv<'a>(&'a self, player: &'a Player, inv_index: Option<i32>, item: &'a Item, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if DataConversions::in_array(&Herblaw::unidentifiedHerbs().get(), item.get_catalog_id()) && command.equals_ignore_case(&s("Identify")) {
                self.handle_herb_identify(item, player).await;
            }
        })
    }
    pub fn block_op_inv(&self, player: &Player, inv_index: Option<i32>, item: &Item, command: &Str) -> bool {
        return DataConversions::in_array(&Herblaw::unidentifiedHerbs().get(), item.get_catalog_id()) && command.equals_ignore_case(&s("Identify"));
    }
    pub fn handle_herb_identify<'a>(&'a self, herb: &'a Item, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            if !Functions::config().f().member_world.get() {
                player.send_member_error_message();
                return;
            }
            let herb_def: ItemUnIdentHerbDef = herb.get_un_ident_herb_def(&player.get_world());
            if herb_def.is_null() {
                return;
            }
            if player.get_skills().get_level(Skill::HERBLAW().get().id().unwrap()) < herb_def.get_level_required() {
                player.player_server_message(MessageType::QUEST, &s("You cannot identify this herb"));
                player.player_server_message(MessageType::QUEST, &s("you need a higher herblaw level"));
                return;
            }
            if player.get_quest_stage(ServerConstantsQuests::DRUIDIC_RITUAL) != -1 {
                player.message(&s("You need to complete Druidic ritual quest first"));
                return;
            }
            let mut repeat: i32 = 1;
            Functions::startbatch(repeat);
            self.batch_identify(player, herb, &herb_def).await;
        })
    }
    pub fn batch_identify<'a>(&'a self, player: &'a Player, herb: &'a Item, herb_def: &'a ItemUnIdentHerbDef) -> Later<'a, ()> {
        Box::pin(async move {
            if !Functions::can_receive(player, &Item::new(herb_def.get_new_id())) {
                player.message(&s("Your client does not support the desired object"));
                return;
            }
            if player.get_skills().get_level(Skill::HERBLAW().get().id().unwrap()) < herb_def.get_level_required() {
                player.player_server_message(MessageType::QUEST, &s("You cannot identify this herb"));
                player.player_server_message(MessageType::QUEST, &s("you need a higher herblaw level"));
                return;
            }
            if player.get_quest_stage(ServerConstantsQuests::DRUIDIC_RITUAL) != -1 {
                player.message(&s("You need to complete Druidic ritual quest first"));
                return;
            }
            let new_item: Item = Item::new(herb_def.get_new_id());
            let herb_to_remove: Item = player.get_carried_items().get_inventory().get(player.get_carried_items().get_inventory().get_last_index_by_id_2(herb.get_catalog_id(), &Optional::of(&Some(false))));
            if herb_to_remove.is_null() {
                return;
            }
            player.get_carried_items().remove(&herb_to_remove);
            player.get_carried_items().get_inventory().add(&new_item);
            player.player_server_message(MessageType::QUEST, &cat!("This herb is ", new_item.get_def(&player.get_world()).get_name()));
            self.give_herb_experience(player, herb);
            Functions::updatebatch();
            if !Functions::ifinterrupted() && !Functions::isbatchcomplete() {
                Functions::delay_1(2).await;
                self.batch_identify(player, herb, herb_def).await;
            }
        })
    }
    pub fn give_herb_experience(&self, player: &Player, item: &Item) {
        let herb_def: ItemUnIdentHerbDef = item.get_un_ident_herb_def(&player.get_world());
        if herb_def.is_null() {
            return;
        }
        player.inc_exp(Skill::HERBLAW().get().id().unwrap(), herb_def.get_exp(), true);
    }
    pub fn on_use_inv<'a>(&'a self, player: &'a Player, inv_index: Option<i32>, item: &'a Item, used_with: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            let mut second_def: ItemHerbSecond = null();
            let item_id: i32 = item.get_catalog_id();
            let used_with_id: i32 = used_with.get_catalog_id();
            let carried_items: CarriedItems = player.get_carried_items();
            if !({ let given: ItemHerbSecond = player.get_world().get_server().get_entity_handler().get_item_herb_second(item_id, used_with_id); second_def = given.clone(); given }).is_null() {
                self.do_herb_second(player, item, used_with, &second_def, false).await;
            } else if !({ let given: ItemHerbSecond = player.get_world().get_server().get_entity_handler().get_item_herb_second(used_with_id, item_id); second_def = given.clone(); given }).is_null() {
                self.do_herb_second(player, used_with, item, &second_def, true).await;
            } else if item_id == ItemId::PESTLE_AND_MORTAR.id() {
                self.do_grind(player, item, used_with).await;
            } else if used_with_id == ItemId::PESTLE_AND_MORTAR.id() {
                self.do_grind(player, used_with, item).await;
            } else if item_id == ItemId::VIAL.id() {
                self.do_herblaw(player, item, used_with).await;
            } else if used_with_id == ItemId::VIAL.id() {
                self.do_herblaw(player, used_with, item).await;
            } else if item_id == ItemId::UNFINISHED_OGRE_POTION.id() && used_with_id == ItemId::GROUND_BAT_BONES.id() {
                self.make_liquid(player, used_with, item, true).await;
            } else if item_id == ItemId::GROUND_BAT_BONES.id() && used_with_id == ItemId::UNFINISHED_OGRE_POTION.id() {
                self.make_liquid(player, item, used_with, false).await;
            } else if item_id == ItemId::UNFINISHED_POTION.id() && (used_with_id == ItemId::GROUND_BAT_BONES.id() || used_with_id == ItemId::GUAM_LEAF.id()) {
                self.make_liquid(player, item, used_with, false).await;
            } else if used_with_id == ItemId::UNFINISHED_POTION.id() && (item_id == ItemId::GROUND_BAT_BONES.id() || item_id == ItemId::GUAM_LEAF.id()) {
                self.make_liquid(player, used_with, item, true).await;
            } else if used_with_id == ItemId::NITROGLYCERIN.id() && item_id == ItemId::AMMONIUM_NITRATE.id() || used_with_id == ItemId::AMMONIUM_NITRATE.id() && item_id == ItemId::NITROGLYCERIN.id() {
                if player.get_skills().get_level(Skill::HERBLAW().get().id().unwrap()) < 10 {
                    player.player_server_message(MessageType::QUEST, &s("You need to have a herblaw level of 10 or over to mix this liquid"));
                    return;
                }
                if player.get_quest_stage(ServerConstantsQuests::DRUIDIC_RITUAL) != -1 {
                    player.message(&s("You need to complete Druidic ritual quest first"));
                    return;
                }
                player.inc_exp(Skill::HERBLAW().get().id().unwrap(), 20, true);
                player.player_server_message(MessageType::QUEST, &s("You mix the nitrate powder into the liquid"));
                player.message(&s("It has produced a foul mixture"));
                Functions::thinkbubble(&Item::new(ItemId::AMMONIUM_NITRATE.id()));
                carried_items.remove(&Item::new(ItemId::AMMONIUM_NITRATE.id()));
                carried_items.remove(&Item::new(ItemId::NITROGLYCERIN.id()));
                carried_items.get_inventory().add(&Item::new(ItemId::MIXED_CHEMICALS_1.id()));
            } else if used_with_id == ItemId::GROUND_CHARCOAL.id() && item_id == ItemId::MIXED_CHEMICALS_1.id() || used_with_id == ItemId::MIXED_CHEMICALS_1.id() && item_id == ItemId::GROUND_CHARCOAL.id() {
                if player.get_skills().get_level(Skill::HERBLAW().get().id().unwrap()) < 10 {
                    player.player_server_message(MessageType::QUEST, &s("You need to have a herblaw level of 10 or over to mix this liquid"));
                    return;
                }
                if player.get_quest_stage(ServerConstantsQuests::DRUIDIC_RITUAL) != -1 {
                    player.message(&s("You need to complete Druidic ritual quest first"));
                    return;
                }
                player.inc_exp(Skill::HERBLAW().get().id().unwrap(), 25, true);
                player.player_server_message(MessageType::QUEST, &s("You mix the charcoal into the liquid"));
                player.message(&s("It has produced an even fouler mixture"));
                Functions::thinkbubble(&Item::new(ItemId::GROUND_CHARCOAL.id()));
                carried_items.remove(&Item::new(ItemId::GROUND_CHARCOAL.id()));
                carried_items.remove(&Item::new(ItemId::MIXED_CHEMICALS_1.id()));
                carried_items.get_inventory().add(&Item::new(ItemId::MIXED_CHEMICALS_2.id()));
            } else if used_with_id == ItemId::ARCENIA_ROOT.id() && item_id == ItemId::MIXED_CHEMICALS_2.id() || used_with_id == ItemId::MIXED_CHEMICALS_2.id() && item_id == ItemId::ARCENIA_ROOT.id() {
                if player.get_skills().get_level(Skill::HERBLAW().get().id().unwrap()) < 10 {
                    player.player_server_message(MessageType::QUEST, &s("You need to have a herblaw level of 10 or over to mix this liquid"));
                    return;
                }
                if player.get_quest_stage(ServerConstantsQuests::DRUIDIC_RITUAL) != -1 {
                    player.message(&s("You need to complete Druidic ritual quest first"));
                    return;
                }
                player.inc_exp(Skill::HERBLAW().get().id().unwrap(), 30, true);
                player.message(&s("You mix the root into the mixture"));
                player.message(&s("You produce a potentially explosive compound..."));
                Functions::thinkbubble(&Item::new(ItemId::ARCENIA_ROOT.id()));
                carried_items.remove(&Item::new(ItemId::ARCENIA_ROOT.id()));
                carried_items.remove(&Item::new(ItemId::MIXED_CHEMICALS_2.id()));
                carried_items.get_inventory().add(&Item::new(ItemId::EXPLOSIVE_COMPOUND.id()));
                Functions::say_3(player, &null(), &arr!([s("Excellent this looks just right")])).await;
            } else if used_with_id == ItemId::UNFINISHED_HARRALANDER_POTION.id() && item_id == ItemId::BLAMISH_SNAIL_SLIME.id() || used_with_id == ItemId::BLAMISH_SNAIL_SLIME.id() && item_id == ItemId::UNFINISHED_HARRALANDER_POTION.id() {
                if player.get_skills().get_level(Skill::HERBLAW().get().id().unwrap()) < 25 {
                    player.player_server_message(MessageType::QUEST, &s("You need a herblaw level of 25 to make this potion"));
                    return;
                }
                if player.get_quest_stage(ServerConstantsQuests::DRUIDIC_RITUAL) != -1 {
                    player.message(&s("You need to complete Druidic ritual quest first"));
                    return;
                }
                player.inc_exp(Skill::HERBLAW().get().id().unwrap(), 320, true);
                player.message(&s("You mix the slime into your potion"));
                carried_items.remove(&Item::new(ItemId::UNFINISHED_HARRALANDER_POTION.id()));
                carried_items.remove(&Item::new(ItemId::BLAMISH_SNAIL_SLIME.id()));
                carried_items.get_inventory().add(&Item::new(ItemId::BLAMISH_OIL.id()));
            } else if used_with_id == ItemId::SNAKES_WEED_SOLUTION.id() && item_id == ItemId::ARDRIGAL.id() || used_with_id == ItemId::ARDRIGAL.id() && item_id == ItemId::SNAKES_WEED_SOLUTION.id() {
                if player.get_skills().get_level(Skill::HERBLAW().get().id().unwrap()) < 45 {
                    player.player_server_message(MessageType::QUEST, &s("You need to have a herblaw level of 45 or over to mix this potion"));
                    return;
                }
                if player.get_quest_stage(ServerConstantsQuests::DRUIDIC_RITUAL) != -1 {
                    player.message(&s("You need to complete Druidic ritual quest first"));
                    return;
                }
                if player.get_quest_stage(ServerConstantsQuests::LEGENDS_QUEST) >= 0 && player.get_quest_stage(ServerConstantsQuests::LEGENDS_QUEST) < 7 {
                    player.message(&s("You're not quite sure what effect this will have."));
                    player.message(&s("You decide against experimenting."));
                    return;
                }
                player.message(&s("You add the Ardrigal to the Snakesweed Solution."));
                player.message(&s("The mixture seems to bubble slightly with a strange effervescence..."));
                carried_items.remove(&Item::new(ItemId::ARDRIGAL.id()));
                carried_items.remove(&Item::new(ItemId::SNAKES_WEED_SOLUTION.id()));
                carried_items.get_inventory().add(&Item::new(ItemId::GUJUO_POTION.id()));
            } else if used_with_id == ItemId::ARDRIGAL_SOLUTION.id() && item_id == ItemId::SNAKE_WEED.id() || used_with_id == ItemId::SNAKE_WEED.id() && item_id == ItemId::ARDRIGAL_SOLUTION.id() {
                if player.get_skills().get_level(Skill::HERBLAW().get().id().unwrap()) < 45 {
                    player.player_server_message(MessageType::QUEST, &s("You need to have a herblaw level of 45 or over to mix this potion"));
                    return;
                }
                if player.get_quest_stage(ServerConstantsQuests::DRUIDIC_RITUAL) != -1 {
                    player.message(&s("You need to complete Druidic ritual quest first"));
                    return;
                }
                if player.get_quest_stage(ServerConstantsQuests::LEGENDS_QUEST) >= 0 && player.get_quest_stage(ServerConstantsQuests::LEGENDS_QUEST) < 7 {
                    player.message(&s("You're not quite sure what effect this will have."));
                    player.message(&s("You decide against experimenting."));
                    return;
                }
                player.message(&s("You add the Snake Weed to the Ardrigal solution."));
                player.message(&s("The mixture seems to bubble slightly with a strange effervescence..."));
                carried_items.remove(&Item::new(ItemId::SNAKE_WEED.id()));
                carried_items.remove(&Item::new(ItemId::ARDRIGAL_SOLUTION.id()));
                carried_items.get_inventory().add(&Item::new(ItemId::GUJUO_POTION.id()));
            }
            let runecraft: bool = false;
            let fish_oil: bool = item_id == ItemId::FISH_OIL.id() || used_with_id == ItemId::FISH_OIL.id();
            let marrentill: bool = item_id == ItemId::UNFINISHED_MARRENTILL_POTION.id() || used_with_id == ItemId::UNFINISHED_MARRENTILL_POTION.id();
            let avantoe: bool = item_id == ItemId::UNFINISHED_AVANTOE_POTION.id() || used_with_id == ItemId::UNFINISHED_AVANTOE_POTION.id();
            if runecraft && (fish_oil && marrentill || fish_oil && avantoe) {
                if item_id == ItemId::FISH_OIL.id() {
                    self.do_custom_herb_second(player, used_with_id, item_id).await;
                } else {
                    self.do_custom_herb_second(player, item_id, used_with_id).await;
                }
            }
            let harvesting: bool = false;
            let sara_wine: bool = item_id == ItemId::WINE_OF_SARADOMIN.id() || used_with_id == ItemId::WINE_OF_SARADOMIN.id();
            let dragonfruit: bool = item_id == ItemId::SLICED_DRAGONFRUIT.id() || used_with_id == ItemId::SLICED_DRAGONFRUIT.id();
            let coconut: bool = item_id == ItemId::HALF_COCONUT.id() || used_with_id == ItemId::HALF_COCONUT.id();
            let dwarfweed: bool = item_id == ItemId::UNFINISHED_DWARFWEED_POTION.id() || used_with_id == ItemId::UNFINISHED_DWARFWEED_POTION.id();
            let torstol: bool = item_id == ItemId::UNFINISHED_TORSTOL_POTION.id() || used_with_id == ItemId::UNFINISHED_TORSTOL_POTION.id();
            let reg_potion: bool = item_id == ItemId::FULL_MAGIC_POTION.id() || used_with_id == ItemId::FULL_MAGIC_POTION.id() || item_id == ItemId::FULL_RANGING_POTION.id() || used_with_id == ItemId::FULL_RANGING_POTION.id();
            if harvesting && (sara_wine && dwarfweed || dragonfruit && torstol || coconut && reg_potion) {
                if item_id == ItemId::WINE_OF_SARADOMIN.id() || item_id == ItemId::SLICED_DRAGONFRUIT.id() || item_id == ItemId::HALF_COCONUT.id() {
                    self.do_custom_herb_second(player, used_with_id, item_id).await;
                } else {
                    self.do_custom_herb_second(player, item_id, used_with_id).await;
                }
            }
        })
    }
    pub fn block_use_inv(&self, player: &Player, inv_index: Option<i32>, item: &Item, used_with: &Item) -> bool {
        let item_id: i32 = item.get_catalog_id();
        let used_with_id: i32 = used_with.get_catalog_id();
        if !player.get_world().get_server().get_entity_handler().get_item_herb_second(item_id, used_with_id).is_null() || !player.get_world().get_server().get_entity_handler().get_item_herb_second(used_with_id, item_id).is_null() {
            return true;
        } else if item_id == ItemId::PESTLE_AND_MORTAR.id() || used_with_id == ItemId::PESTLE_AND_MORTAR.id() {
            return true;
        } else if item_id == ItemId::VIAL.id() || used_with_id == ItemId::VIAL.id() {
            return true;
        } else if item_id == ItemId::UNFINISHED_OGRE_POTION.id() && used_with_id == ItemId::GROUND_BAT_BONES.id() || item_id == ItemId::GROUND_BAT_BONES.id() && used_with_id == ItemId::UNFINISHED_OGRE_POTION.id() {
            return true;
        } else if item_id == ItemId::UNFINISHED_POTION.id() && (used_with_id == ItemId::GROUND_BAT_BONES.id() || used_with_id == ItemId::GUAM_LEAF.id()) || used_with_id == ItemId::UNFINISHED_POTION.id() && (item_id == ItemId::GROUND_BAT_BONES.id() || item_id == ItemId::GUAM_LEAF.id()) {
            return true;
        } else if used_with_id == ItemId::NITROGLYCERIN.id() && item_id == ItemId::AMMONIUM_NITRATE.id() || used_with_id == ItemId::AMMONIUM_NITRATE.id() && item_id == ItemId::NITROGLYCERIN.id() {
            return true;
        } else if used_with_id == ItemId::GROUND_CHARCOAL.id() && item_id == ItemId::MIXED_CHEMICALS_1.id() || used_with_id == ItemId::MIXED_CHEMICALS_1.id() && item_id == ItemId::GROUND_CHARCOAL.id() {
            return true;
        } else if used_with_id == ItemId::ARCENIA_ROOT.id() && item_id == ItemId::MIXED_CHEMICALS_2.id() || used_with_id == ItemId::MIXED_CHEMICALS_2.id() && item_id == ItemId::ARCENIA_ROOT.id() {
            return true;
        } else if used_with_id == ItemId::UNFINISHED_HARRALANDER_POTION.id() && item_id == ItemId::BLAMISH_SNAIL_SLIME.id() || used_with_id == ItemId::BLAMISH_SNAIL_SLIME.id() && item_id == ItemId::UNFINISHED_HARRALANDER_POTION.id() {
            return true;
        } else if used_with_id == ItemId::SNAKES_WEED_SOLUTION.id() && item_id == ItemId::ARDRIGAL.id() || used_with_id == ItemId::ARDRIGAL.id() && item_id == ItemId::SNAKES_WEED_SOLUTION.id() {
            return true;
        } else if used_with_id == ItemId::ARDRIGAL_SOLUTION.id() && item_id == ItemId::SNAKE_WEED.id() || used_with_id == ItemId::SNAKE_WEED.id() && item_id == ItemId::ARDRIGAL_SOLUTION.id() {
            return true;
        }
        let runecraft: bool = false;
        let fish_oil: bool = item_id == ItemId::FISH_OIL.id() || used_with_id == ItemId::FISH_OIL.id();
        let marrentill: bool = item_id == ItemId::UNFINISHED_MARRENTILL_POTION.id() || used_with_id == ItemId::UNFINISHED_MARRENTILL_POTION.id();
        let avantoe: bool = item_id == ItemId::UNFINISHED_AVANTOE_POTION.id() || used_with_id == ItemId::UNFINISHED_AVANTOE_POTION.id();
        if runecraft && (fish_oil && marrentill || fish_oil && avantoe) {
            return true;
        }
        let harvesting: bool = false;
        let sara_wine: bool = item_id == ItemId::WINE_OF_SARADOMIN.id() || used_with_id == ItemId::WINE_OF_SARADOMIN.id();
        let dragonfruit: bool = item_id == ItemId::SLICED_DRAGONFRUIT.id() || used_with_id == ItemId::SLICED_DRAGONFRUIT.id();
        let coconut: bool = item_id == ItemId::HALF_COCONUT.id() || used_with_id == ItemId::HALF_COCONUT.id();
        let dwarfweed: bool = item_id == ItemId::UNFINISHED_DWARFWEED_POTION.id() || used_with_id == ItemId::UNFINISHED_DWARFWEED_POTION.id();
        let torstol: bool = item_id == ItemId::UNFINISHED_TORSTOL_POTION.id() || used_with_id == ItemId::UNFINISHED_TORSTOL_POTION.id();
        let reg_potion: bool = item_id == ItemId::FULL_MAGIC_POTION.id() || used_with_id == ItemId::FULL_MAGIC_POTION.id() || item_id == ItemId::FULL_RANGING_POTION.id() || used_with_id == ItemId::FULL_RANGING_POTION.id();
        if harvesting && (sara_wine && dwarfweed || dragonfruit && torstol || coconut && reg_potion) {
            return true;
        }
        return false;
    }
    pub fn do_herblaw<'a>(&'a self, player: &'a Player, vial: &'a Item, herb: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            let vial_id: i32 = vial.get_catalog_id();
            let herb_id: i32 = herb.get_catalog_id();
            let carried_items: CarriedItems = player.get_carried_items();
            if !Functions::config().f().member_world.get() {
                player.send_member_error_message();
                return;
            }
            if vial_id == ItemId::VIAL.id() && herb_id == ItemId::GROUND_BAT_BONES.id() {
                player.message(&s("You mix the ground bones into the water"));
                player.message(&s("Fizz!!!"));
                Functions::say_3(player, &null(), &arr!([s("Oh dear, the mixture has evaporated!"), s("It's useless...")])).await;
                carried_items.remove(&Item::new(vial_id));
                carried_items.remove(&Item::new(herb_id));
                carried_items.get_inventory().add(&Item::new(ItemId::EMPTY_VIAL.id()));
                return;
            }
            if vial_id == ItemId::VIAL.id() && herb_id == ItemId::JANGERBERRIES.id() {
                player.message(&s("You mix the berries into the water"));
                carried_items.remove(&Item::new(vial_id));
                carried_items.remove(&Item::new(herb_id));
                carried_items.get_inventory().add(&Item::new(ItemId::UNFINISHED_POTION.id()));
                return;
            }
            if vial_id == ItemId::VIAL.id() && herb_id == ItemId::ARDRIGAL.id() {
                player.message(&s("You put the ardrigal herb into the watervial."));
                player.message(&s("You make a solution of Ardrigal."));
                carried_items.remove(&Item::new(vial_id));
                carried_items.remove(&Item::new(herb_id));
                carried_items.get_inventory().add(&Item::new(ItemId::ARDRIGAL_SOLUTION.id()));
                return;
            }
            if vial_id == ItemId::VIAL.id() && herb_id == ItemId::SNAKE_WEED.id() {
                player.message(&s("You put the Snake Weed herb into the watervial."));
                player.message(&s("You make a solution of Snake Weed."));
                carried_items.remove(&Item::new(vial_id));
                carried_items.remove(&Item::new(herb_id));
                carried_items.get_inventory().add(&Item::new(ItemId::SNAKES_WEED_SOLUTION.id()));
                return;
            }
            let herb_def: ItemHerbDef = player.get_world().get_server().get_entity_handler().get_item_herb_def(herb_id);
            if herb_def.is_null() {
                return;
            }
            let mut repeat: i32 = 1;
            Functions::startbatch(repeat);
            self.batch_potion_making(player, herb, &herb_def, vial).await;
        })
    }
    pub fn batch_potion_making<'a>(&'a self, player: &'a Player, herb: &'a Item, herb_def: &'a ItemHerbDef, vial: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            let mut herb = herb.clone();
            let mut vial = vial.clone();
            if !Functions::can_receive(player, &Item::new(herb_def.get_potion_id())) {
                player.message(&s("Your client does not support the desired object"));
                return;
            }
            let ci: CarriedItems = player.get_carried_items();
            if player.get_skills().get_level(Skill::HERBLAW().get().id().unwrap()) < herb_def.get_req_level() {
                player.player_server_message(MessageType::QUEST, &cat!("you need level ", herb_def.get_req_level(), " herblaw to make this potion"));
                return;
            }
            if player.get_quest_stage(ServerConstantsQuests::DRUIDIC_RITUAL) != -1 {
                player.message(&s("You need to complete Druidic ritual quest first"));
                return;
            }
            herb = player.get_carried_items().get_inventory().get(player.get_carried_items().get_inventory().get_last_index_by_id_2(herb.get_catalog_id(), &Optional::of(&Some(false))));
            vial = player.get_carried_items().get_inventory().get(player.get_carried_items().get_inventory().get_last_index_by_id_2(vial.get_catalog_id(), &Optional::of(&Some(false))));
            if vial.is_null() || herb.is_null() {
                return;
            }
            let herb_name: Str = herb.get_def(&player.get_world()).get_name();
            player.player_server_message(MessageType::QUEST, &cat!("You put the ", herb_name, " into the vial of water"));
            player.play_sound(&s("mix"));
            ci.remove(&vial);
            if SkillCapes::should_activate(player, ItemId::HERBLAW_CAPE) {
                Functions::mes(&arr!([cat!("@gr2@Your Herblaw cape activates, saving your ", herb_name)]));
            } else {
                ci.remove(&herb);
            }
            ci.get_inventory().add(&Item::new(herb_def.get_potion_id()));
            Functions::updatebatch();
            if !Functions::ifinterrupted() && !Functions::isbatchcomplete() {
                Functions::delay_1(2).await;
                self.batch_potion_making(player, &herb, herb_def, &vial).await;
            }
        })
    }
    pub fn do_herb_second<'a>(&'a self, player: &'a Player, second: &'a Item, unfinished: &'a Item, def: &'a ItemHerbSecond, is_swapped: bool) -> Later<'a, ()> {
        Box::pin(async move {
            let second_id: i32 = second.get_catalog_id();
            let unfinished_id: i32 = unfinished.get_catalog_id();
            if !Functions::config().f().member_world.get() {
                player.send_member_error_message();
                return;
            }
            if unfinished_id != def.get_unfinished_id() {
                return;
            }
            let bubble_item: Shared<Item> = Shared::<Item>::new();
            bubble_item.set(&null::<Item>());
            if second_id == ItemId::JANGERBERRIES.id() && unfinished_id == ItemId::UNFINISHED_GUAM_POTION.id() && (player.get_quest_stage(ServerConstantsQuests::WATCHTOWER) >= 0 && player.get_quest_stage(ServerConstantsQuests::WATCHTOWER) < 6) {
                Functions::say_3(player, &null(), &arr!([s("Hmmm...perhaps I shouldn't try and mix these items together"), s("It might have unpredictable results...")])).await;
                return;
            } else if second_id == ItemId::JANGERBERRIES.id() && unfinished_id == ItemId::UNFINISHED_GUAM_POTION.id() {
                if !is_swapped {
                    bubble_item.set(unfinished);
                } else {
                    bubble_item.set(second);
                }
            }
            let mut repeat: i32 = 1;
            Functions::startbatch(repeat);
            self.batch_potion_secondary(player, unfinished, second, def, &bubble_item).await;
        })
    }
    pub fn batch_potion_secondary<'a>(&'a self, player: &'a Player, unfinished: &'a Item, second: &'a Item, def: &'a ItemHerbSecond, bubble_item: &'a Shared<Item>) -> Later<'a, ()> {
        Box::pin(async move {
            let mut unfinished = unfinished.clone();
            let mut second = second.clone();
            if !Functions::can_receive(player, &Item::new(def.get_potion_id())) {
                player.message(&s("Your client does not support the desired object"));
                return;
            }
            if player.get_skills().get_level(Skill::HERBLAW().get().id().unwrap()) < def.get_req_level() {
                player.player_server_message(MessageType::QUEST, &cat!("You need a herblaw level of ", def.get_req_level(), " to make this potion"));
                return;
            }
            if player.get_quest_stage(ServerConstantsQuests::DRUIDIC_RITUAL) != -1 {
                player.message(&s("You need to complete Druidic ritual quest first"));
                return;
            }
            let carried_items: CarriedItems = player.get_carried_items();
            unfinished = carried_items.get_inventory().get(carried_items.get_inventory().get_last_index_by_id_2(unfinished.get_catalog_id(), &Optional::of(&Some(false))));
            second = carried_items.get_inventory().get(carried_items.get_inventory().get_last_index_by_id_2(second.get_catalog_id(), &Optional::of(&Some(false))));
            if unfinished.is_null() || second.is_null() {
                return;
            }
            if !bubble_item.get().is_null() {
                Functions::thinkbubble(&bubble_item.get());
            }
            let second_name: Str = second.get_def(&player.get_world()).get_name();
            player.player_server_message(MessageType::QUEST, &cat!("You mix the ", second_name, " into your potion"));
            player.play_sound(&s("mix"));
            carried_items.remove(&unfinished);
            if SkillCapes::should_activate(player, ItemId::HERBLAW_CAPE) {
                Functions::mes(&arr!([cat!("@gr2@Your Herblaw cape activates, saving your ", second_name)]));
            } else {
                carried_items.remove(&second);
            }
            carried_items.get_inventory().add(&Item::new_int_int(def.get_potion_id(), 1));
            player.inc_exp(Skill::HERBLAW().get().id().unwrap(), def.get_exp(), true);
            Functions::updatebatch();
            if !Functions::ifinterrupted() && !Functions::isbatchcomplete() {
                Functions::delay_1(2).await;
                self.batch_potion_secondary(player, &unfinished, &second, def, bubble_item).await;
            }
        })
    }
    pub fn do_custom_herb_second<'a>(&'a self, player: &'a Player, unfinished_pot_id: i32, secondary_id: i32) -> Later<'a, ()> {
        Box::pin(async move {
            if !Functions::config().f().member_world.get() {
                player.send_member_error_message();
                return;
            }
            let mut req_level: i32 = 1;
            let mut xp: i32 = 0;
            let mut result_id: i32 = -1;
            let mut required_count: i32 = 1;
            if unfinished_pot_id == ItemId::UNFINISHED_MARRENTILL_POTION.id() {
                xp = 200;
                req_level = 12;
                result_id = ItemId::FULL_RUNECRAFT_POTION.id();
                required_count = 10;
            } else if unfinished_pot_id == ItemId::UNFINISHED_AVANTOE_POTION.id() {
                xp = 500;
                req_level = 57;
                result_id = ItemId::FULL_SUPER_RUNECRAFT_POTION.id();
                required_count = 10;
            } else if unfinished_pot_id == ItemId::UNFINISHED_DWARFWEED_POTION.id() {
                xp = 690;
                req_level = 76;
                result_id = ItemId::FULL_MAGIC_POTION.id();
            } else if unfinished_pot_id == ItemId::UNFINISHED_TORSTOL_POTION.id() {
                xp = 720;
                req_level = 81;
                result_id = ItemId::FULL_POTION_OF_SARADOMIN.id();
            } else if unfinished_pot_id == ItemId::FULL_RANGING_POTION.id() {
                xp = 730;
                req_level = 83;
                result_id = ItemId::FULL_SUPER_RANGING_POTION.id();
            } else if unfinished_pot_id == ItemId::FULL_MAGIC_POTION.id() {
                xp = 740;
                req_level = 85;
                result_id = ItemId::FULL_SUPER_MAGIC_POTION.id();
            }
            if player.get_level(Skill::HERBLAW().get().id().unwrap()) < req_level {
                player.player_server_message(MessageType::QUEST, &cat!("You need a herblaw level of ", req_level, " to make this potion"));
                return;
            }
            if player.get_quest_stage(ServerConstantsQuests::DRUIDIC_RITUAL) != -1 {
                player.message(&s("You need to complete Druidic ritual quest first"));
                return;
            }
            if player.get_carried_items().get_inventory().count_id_2(secondary_id, &Optional::of(&Some(false))) < required_count && secondary_id == ItemId::FISH_OIL.id() {
                player.message(&s("You don't have enough Fish oil to make this potion"));
                return;
            }
            if result_id == -1 {
                return;
            }
            let mut repeat: i32 = 1;
            Functions::startbatch(repeat);
            self.batch_custom_herb_second(player, unfinished_pot_id, secondary_id, result_id, xp, required_count).await;
        })
    }
    pub fn batch_custom_herb_second<'a>(&'a self, player: &'a Player, unfinished_pot_id: i32, secondary_id: i32, result_id: i32, xp: i32, required_secondaries: i32) -> Later<'a, ()> {
        Box::pin(async move {
            if !Functions::can_receive(player, &Item::new(result_id)) {
                player.message(&s("Your client does not support the desired object"));
                return;
            }
            let unfinished: Item = player.get_carried_items().get_inventory().get(player.get_carried_items().get_inventory().get_last_index_by_id_2(unfinished_pot_id, &Optional::of(&Some(false))));
            let secondary: Item = player.get_carried_items().get_inventory().get(player.get_carried_items().get_inventory().get_last_index_by_id_2(secondary_id, &Optional::of(&Some(false))));
            if unfinished.is_null() || secondary.is_null() {
                return;
            }
            if secondary.get_amount() < required_secondaries {
                return;
            }
            let secondary_name: Str = secondary.get_def(&player.get_world()).get_name();
            player.player_server_message(MessageType::QUEST, &cat!("You mix the ", secondary_name, " into your potion"));
            player.play_sound(&s("mix"));
            player.get_carried_items().remove(&unfinished);
            if SkillCapes::should_activate(player, ItemId::HERBLAW_CAPE) {
                Functions::mes(&arr!([cat!("@gr2@Your Herblaw cape activates, saving your ", secondary_name)]));
            } else {
                player.get_carried_items().remove(&Item::new_int_int(secondary_id, required_secondaries));
            }
            player.get_carried_items().get_inventory().add(&Item::new(result_id));
            player.inc_exp(Skill::HERBLAW().get().id().unwrap(), xp, true);
            Functions::updatebatch();
            if !Functions::ifinterrupted() && !Functions::isbatchcomplete() {
                Functions::delay_1(2).await;
                self.batch_custom_herb_second(player, unfinished_pot_id, secondary_id, result_id, xp, required_secondaries).await;
            }
        })
    }
    pub fn make_liquid<'a>(&'a self, player: &'a Player, ingredient: &'a Item, unfinished_pot: &'a Item, is_swapped: bool) -> Later<'a, bool> {
        Box::pin(async move {
            if !Functions::config().f().member_world.get() {
                player.send_member_error_message();
                return false;
            }
            let unfinished_pot_id: i32 = unfinished_pot.get_catalog_id();
            let ingredient_id: i32 = ingredient.get_catalog_id();
            let carried_items: CarriedItems = player.get_carried_items();
            if unfinished_pot_id == ItemId::UNFINISHED_POTION.id() && (ingredient_id == ItemId::GROUND_BAT_BONES.id() || ingredient_id == ItemId::GUAM_LEAF.id()) || ingredient_id == ItemId::UNFINISHED_POTION.id() && (unfinished_pot_id == ItemId::GROUND_BAT_BONES.id() || unfinished_pot_id == ItemId::GUAM_LEAF.id()) {
                player.player_server_message(MessageType::QUEST, &cat!("You mix the liquid with the ", ingredient.get_def(&player.get_world()).get_name().to_lower_case()));
                player.message(&s("Bang!!!"));
                Functions::display_teleport_bubble(player, player.get_x(), player.get_y(), true);
                player.damage(8);
                Functions::say_3(player, &null(), &arr!([s("Ow!")])).await;
                player.player_server_message(MessageType::QUEST, &s("You mixed this ingredients incorrectly and the mixture exploded!"));
                carried_items.remove(&Item::new(unfinished_pot_id));
                carried_items.remove(&Item::new(ingredient_id));
                carried_items.get_inventory().add(&Item::new_int_int(ItemId::EMPTY_VIAL.id(), 1));
                return false;
            }
            if unfinished_pot_id == ItemId::UNFINISHED_OGRE_POTION.id() && ingredient_id == ItemId::GROUND_BAT_BONES.id() || unfinished_pot_id == ItemId::GROUND_BAT_BONES.id() && ingredient_id == ItemId::UNFINISHED_OGRE_POTION.id() {
                if player.get_skills().get_level(Skill::HERBLAW().get().id().unwrap()) < 14 {
                    player.player_server_message(MessageType::QUEST, &s("You need to have a herblaw level of 14 or over to mix this liquid"));
                    return false;
                }
                if player.get_quest_stage(ServerConstantsQuests::DRUIDIC_RITUAL) != -1 {
                    player.message(&s("You need to complete Druidic ritual quest first"));
                    return false;
                }
                if player.get_quest_stage(ServerConstantsQuests::WATCHTOWER) >= 0 && player.get_quest_stage(ServerConstantsQuests::WATCHTOWER) < 6 {
                    Functions::say_3(player, &null(), &arr!([s("Hmmm...perhaps I shouldn't try and mix these items together"), s("It might have unpredictable results...")])).await;
                    return false;
                } else if carried_items.has_catalog_id(ingredient_id) && carried_items.has_catalog_id(unfinished_pot_id) {
                    if !is_swapped {
                        Functions::thinkbubble(unfinished_pot);
                    } else {
                        Functions::thinkbubble(ingredient);
                    }
                    player.player_server_message(MessageType::QUEST, &cat!("You mix the ", ingredient.get_def(&player.get_world()).get_name().to_lower_case(), " into the liquid"));
                    player.player_server_message(MessageType::QUEST, &s("You produce a strong potion"));
                    carried_items.remove(&Item::new(ingredient_id));
                    carried_items.remove(&Item::new(unfinished_pot_id));
                    carried_items.get_inventory().add(&Item::new(ItemId::OGRE_POTION.id()));
                    player.inc_exp(Skill::HERBLAW().get().id().unwrap(), 100, true);
                }
            }
            return false;
        })
    }
    pub fn do_grind<'a>(&'a self, player: &'a Player, mortar: &'a Item, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if !Functions::config().f().member_world.get() {
                player.send_member_error_message();
                return;
            }
            let mut new_id: i32 = -1;
            match ItemId::get_by_id(Some(item.get_catalog_id())).checked() {
                ItemId::UNICORN_HORN => {
                    new_id = ItemId::GROUND_UNICORN_HORN.id();
                }
                ItemId::BLUE_DRAGON_SCALE => {
                    new_id = ItemId::GROUND_BLUE_DRAGON_SCALE.id();
                }
                ItemId::BAT_BONES => {
                    new_id = ItemId::GROUND_BAT_BONES.id();
                }
                ItemId::A_LUMP_OF_CHARCOAL => {
                    new_id = ItemId::GROUND_CHARCOAL.id();
                    player.message(&s("You grind the charcoal to a powder"));
                }
                ItemId::CHOCOLATE_BAR => {
                    new_id = ItemId::CHOCOLATE_DUST.id();
                }
                _ => {}
            }
            if new_id == -1 {
                player.message(&s("Nothing interesting happens"));
                return;
            }
            let mut repeat: i32 = 1;
            Functions::startbatch(repeat);
            self.batch_grind(player, item, new_id).await;
        })
    }
    pub fn batch_grind<'a>(&'a self, player: &'a Player, item: &'a Item, new_id: i32) -> Later<'a, ()> {
        Box::pin(async move {
            let mut item = item.clone();
            if !Functions::can_receive(player, &Item::new(new_id)) {
                player.message(&s("Your client does not support the desired object"));
                return;
            }
            item = player.get_carried_items().get_inventory().get(player.get_carried_items().get_inventory().get_last_index_by_id_2(item.get_catalog_id(), &Optional::of(&Some(false))));
            if item.is_null() {
                return;
            }
            player.get_carried_items().remove(&item);
            let fish: bool = false;
            let mut min: i32 = 1;
            let mut max: i32 = 1;
            if fish {
                min = self.f().oil_per_fish.get().get(&Some(item.get_catalog_id())).at(0);
                max = self.f().oil_per_fish.get().get(&Some(item.get_catalog_id())).at(1);
            }
            if item.get_catalog_id() != ItemId::A_LUMP_OF_CHARCOAL.id() {
                player.player_server_message(MessageType::QUEST, &cat!("You grind the ", if fish { s("fish") } else { item.get_def(&player.get_world()).get_name() }, " to ", if fish { s("oil") } else { s("dust") }));
            }
            if item.get_catalog_id() == ItemId::A_LUMP_OF_CHARCOAL.id() || item.get_catalog_id() == ItemId::BAT_BONES.id() || fish {
                Functions::thinkbubble(&Item::new(ItemId::PESTLE_AND_MORTAR.id()));
            }
            player.get_carried_items().get_inventory().add(&Item::new_int_int(new_id, DataConversions::random(min, max)));
            Functions::updatebatch();
            if !Functions::ifinterrupted() && !Functions::isbatchcomplete() {
                Functions::delay_1(2).await;
                self.batch_grind(player, &item, new_id).await;
            }
        })
    }
}
