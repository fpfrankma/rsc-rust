// Translated from com.openrsc.server.plugins.authentic.skills.smithing.Smithing by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Smithing(SmithingFields): Obj, "com.openrsc.server.plugins.authentic.skills.smithing.Smithing" [UseLocTrigger] {
        dorics_anvil: i32,
        anvil: i32,
        lava_anvil: i32,
    }
    methods {
        USE_LOC_TRIGGER_BLOCK_USE_LOC: fn(&Obj, &Player, &GameObject, &Item) -> bool = |this, player, obj, item| Smithing::of(this).block_use_loc(player, obj, item);
        USE_LOC_TRIGGER_ON_USE_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Item) -> Later<'b, ()> = |this, player, obj, item| Smithing::of(this).on_use_loc(player, obj, item);
    }
}

impl Smithing {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        self.f().dorics_anvil.set(177);
        self.f().anvil.set(50);
        self.f().lava_anvil.set(1285);
    }
    pub fn block_use_loc(&self, player: &Player, obj: &GameObject, item: &Item) -> bool {
        return obj.get_id() == 50 || obj.get_id() == 177 || obj.get_id() == 1285;
    }
    pub fn on_use_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if (obj.get_id() == 177 || obj.get_id() == 50) && item.get_catalog_id() == ItemId::ALUMINIUM_BAR.id() {
                return;
            }
            if obj.get_id() == 1285 {
                if player.get_cache().has_key(&s("miniquest_dwarf_youth_rescue")) && player.get_cache().get_int(&s("miniquest_dwarf_youth_rescue")) == 2 {
                    if item.get_catalog_id() == ItemId::DRAGON_BAR.id() {
                        if !player.get_carried_items().get_inventory().has_in_inventory(ItemId::HAMMER.id()) {
                            player.message(&s("You need a hammer to do that"));
                            return;
                        }
                        if Functions::get_current_level(player, Skill::SMITHING().get().id().unwrap()) < 90 {
                            player.message(&s("You need 90 smithing to work dragon metal"));
                            return;
                        }
                        if player.get_carried_items().remove(&Item::new(ItemId::DRAGON_BAR.id())) > -1 {
                            Functions::give(player, ItemId::DRAGON_METAL_CHAIN.id(), 50);
                            player.inc_exp(Skill::SMITHING().get().id().unwrap(), 1000, true);
                        }
                    } else {
                        player.message(&s("Nothing interesting happens"));
                    }
                }
                return;
            }
            if obj.get_id() == 177 && !self.allow_dorics(player).await {
                return;
            }
            if !self.smithing_checks(obj, item, player) {
                return;
            }
            self.begin_smithing(item, player).await;
        })
    }
    pub fn allow_dorics<'a>(&'a self, player: &'a Player) -> Later<'a, bool> {
        Box::pin(async move {
            if player.get_quest_stage(ServerConstantsQuests::DORICS_QUEST) > -1 {
                let doric: Npc = Functions::ifnearvisnpc(player, NpcId::DORIC.id(), 20);
                if !doric.is_null() {
                    Functions::npcsay(player, &doric, &arr!([s("Heh who said you could use that?")])).await;
                }
                return false;
            }
            return true;
        })
    }
    pub fn smithing_checks(&self, obj: &GameObject, item: &Item, player: &Player) -> bool {
        if !(obj.get_id() == 50 || obj.get_id() == 177) {
            return false;
        }
        if !player.within_range_gameobject_int(obj, 1) {
            return false;
        }
        if item.get_catalog_id() == ItemId::HAMMER.id() {
            player.message(&s("To forge items use the metal you wish to work with the anvil"));
            return false;
        }
        let min_smithing_level: i32 = self.min_smithing_level(item.get_catalog_id());
        if min_smithing_level < 0 && item.get_catalog_id() != ItemId::RIGHT_HALF_DRAGON_SQUARE_SHIELD.id() && item.get_catalog_id() != ItemId::LEFT_HALF_DRAGON_SQUARE_SHIELD.id() {
            player.message(&s("Nothing interesting happens"));
            return false;
        }
        let max_item_id: i32 = 1289;
        let world_supports_gold_smithing: bool = MathUtil::max_unsigned(max_item_id, ItemId::GOLDEN_BOWL.id()) == max_item_id;
        if item.get_catalog_id() == ItemId::GOLD_BAR.id() && !world_supports_gold_smithing {
            player.message(&s("Nothing interesting happens"));
            return false;
        }
        if player.get_skills().get_level(Skill::SMITHING().get().id().unwrap()) < min_smithing_level {
            if item.get_catalog_id() != ItemId::GOLD_BAR.id() {
                player.message(&cat!("You need at least level ", min_smithing_level, " smithing to work with ", item.get_def(&player.get_world()).get_name().to_lower_case().replace_all(&s("bar"), &s(""))));
            } else {
                player.message(&s("You need at least level 50 smithing to work gold..."));
            }
            return false;
        }
        if player.get_carried_items().get_inventory().count_id_2(ItemId::HAMMER.id(), &Optional::of(&Some(false))) < 1 {
            player.player_server_message(MessageType::QUEST, &s("You need a hammer to work the metal with."));
            return false;
        }
        return true;
    }
    pub fn begin_smithing<'a>(&'a self, item: &'a Item, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            if item.get_catalog_id() == ItemId::RIGHT_HALF_DRAGON_SQUARE_SHIELD.id() || item.get_catalog_id() == ItemId::LEFT_HALF_DRAGON_SQUARE_SHIELD.id() {
                self.attempt_dragon_square_combine(item, player).await;
                return;
            }
            let max_item_id: i32 = 1289;
            let world_supports_gold_smithing: bool = MathUtil::max_unsigned(max_item_id, ItemId::GOLDEN_BOWL.id()) == max_item_id;
            if item.get_catalog_id() == ItemId::GOLD_BAR.id() && world_supports_gold_smithing && player.get_quest_stage(ServerConstantsQuests::LEGENDS_QUEST) >= 0 && player.get_quest_stage(ServerConstantsQuests::LEGENDS_QUEST) <= 2 {
                player.message(&s("You're not quite sure what to make from the gold.."));
                return;
            }
            if item.get_catalog_id() == ItemId::GOLD_BAR.id() {
                if world_supports_gold_smithing {
                    player.message(&s("What would you like to make?"));
                    self.handle_gold_smithing(player).await;
                } else {
                    player.message(&s("Nothing interesting happens"));
                }
                return;
            }
            player.message(&s("What would you like to make?"));
            self.handle_smithing(item, player).await;
        })
    }
    pub fn attempt_dragon_square_combine<'a>(&'a self, item: &'a Item, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            if player.get_skills().get_level(Skill::SMITHING().get().id().unwrap()) < 60 {
                player.message(&s("You need a smithing ability of at least 60 to complete this task."));
            } else if player.get_carried_items().get_inventory().count_id_2(ItemId::RIGHT_HALF_DRAGON_SQUARE_SHIELD.id(), &Optional::of(&Some(false))) < 1 || player.get_carried_items().get_inventory().count_id_2(ItemId::LEFT_HALF_DRAGON_SQUARE_SHIELD.id(), &Optional::of(&Some(false))) < 1 {
                player.message(&s("You need the two shield halves to repair the shield."));
            } else {
                Functions::mes(&arr!([s("You set to work trying to fix the ancient shield.")]));
                Functions::delay_1(2).await;
                Functions::mes(&arr!([s("You hammer long and hard and use all of your skill.")]));
                Functions::delay_1(2).await;
                Functions::mes(&arr!([s("Eventually, it is ready...")]));
                Functions::delay_1(2).await;
                Functions::mes(&arr!([s("You have repaired the Dragon Square Shield.")]));
                Functions::delay_1(2).await;
                if player.get_carried_items().remove_items(&arr!([Item::new(ItemId::RIGHT_HALF_DRAGON_SQUARE_SHIELD.id()), Item::new(ItemId::LEFT_HALF_DRAGON_SQUARE_SHIELD.id())])) {
                    player.get_carried_items().get_inventory().add(&Item::new(ItemId::DRAGON_SQUARE_SHIELD.id()));
                    player.inc_exp(Skill::SMITHING().get().id().unwrap(), 300, true);
                }
            }
        })
    }
    pub fn handle_gold_smithing<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            let gold_option: i32 = Functions::multi(player, &arr!([s("Golden bowl."), s("Cancel")])).await;
            if gold_option == 1 {
                return;
            }
            if !Functions::config().f().member_world.get() {
                player.message(&s("This feature is members only"));
                return;
            }
            if !Functions::can_receive(player, &Item::new(ItemId::GOLDEN_BOWL.id())) {
                player.message(&s("Your client does not support the desired object"));
                return;
            }
            if gold_option == 0 {
                if player.get_carried_items().get_inventory().count_id_2(ItemId::GOLD_BAR.id(), &Optional::of(&Some(false))) < 2 {
                    player.message(&s("You need two bars of gold to make this item."));
                    return;
                }
                let to_make: i32 = 1;
                Functions::startbatch(to_make);
                self.batch_gold_smithing(player).await;
            }
        })
    }
    pub fn batch_gold_smithing<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            if player.get_carried_items().get_inventory().count_id_2(ItemId::GOLD_BAR.id(), &Optional::of(&Some(false))) < 2 {
                player.message(&s("You need two bars of gold to make this item."));
                return;
            }
            Functions::mes(&arr!([s("You hammer the metal...")]));
            Functions::delay_1(3).await;
            if !Formulae::break_golden_item(50, player.get_skills().get_level(Skill::SMITHING().get().id().unwrap())) {
                for x in 0..2 {
                    player.get_carried_items().remove(&Item::new(ItemId::GOLD_BAR.id()));
                }
                player.message(&s("You forge a beautiful bowl made out of solid gold."));
                player.get_carried_items().get_inventory().add(&Item::new_int_int(ItemId::GOLDEN_BOWL.id(), 1));
                player.inc_exp(Skill::SMITHING().get().id().unwrap(), 120, true);
            } else {
                player.message(&s("You make a mistake forging the bowl.."));
                Functions::delay_1(3).await;
                player.message(&s("You pour molten gold all over the floor.."));
                player.get_carried_items().remove(&Item::new(ItemId::GOLD_BAR.id()));
                player.inc_exp(Skill::SMITHING().get().id().unwrap(), 4, true);
            }
            Functions::updatebatch();
            if !Functions::ifinterrupted() && !Functions::isbatchcomplete() {
                Functions::delay().await;
                self.batch_gold_smithing(player).await;
            }
        })
    }
    pub fn handle_smithing<'a>(&'a self, item: &'a Item, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            let first_type: i32 = self.first_menu(item, player).await;
            if first_type < 0 {
                return;
            }
            let second_type: i32 = self.second_menu(item, player, first_type).await;
            if second_type < 0 {
                return;
            }
            let to_make: i32 = self.choose_item(player, second_type).await;
            if to_make == -1 {
                return;
            }
            let def: ItemSmithingDef = player.get_world().get_server().get_entity_handler().get_smithing_def(self.get_bar_type(item.get_catalog_id()) * 24 + to_make);
            if def.is_null() {
                player.message(&s("Nothing interesting happens"));
                return;
            }
            let make_count: i32 = self.get_count(&def, item, player);
            if make_count == -1 {
                return;
            }
            Functions::startbatch(make_count);
            self.batch_smithing(player, item, &def).await;
        })
    }
    pub fn batch_smithing<'a>(&'a self, player: &'a Player, item: &'a Item, def: &'a ItemSmithingDef) -> Later<'a, ()> {
        Box::pin(async move {
            if !Functions::can_receive(player, &Item::new(def.get_item_id())) {
                player.message(&s("Your client does not support the desired object"));
                return;
            }
            if player.get_skills().get_level(Skill::SMITHING().get().id().unwrap()) < def.get_required_level() {
                player.message(&cat!("You need to be at least level ", def.get_required_level(), " smithing to do that"));
                return;
            }
            if player.get_carried_items().get_inventory().count_id_2(item.get_catalog_id(), &Optional::of(&Some(false))) < def.get_required_bars() {
                player.message(&cat!("You need ", def.get_required_bars(), " bars of metal to make this item"));
                return;
            }
            player.play_sound(&s("anvil"));
            {
                let mut x: i32 = 0;
                while x < def.get_required_bars() {
                    player.get_carried_items().remove(&Item::new(item.get_catalog_id()));
                    x += 1;
                }
            }
            Functions::thinkbubble(item);
            if player.get_world().get_server().get_entity_handler().get_item_def(def.get_item_id()).is_stackable() {
                player.player_server_message(MessageType::QUEST, &cat!("You hammer the metal and make ", def.get_amount(), " ", player.get_world().get_server().get_entity_handler().get_item_def(def.get_item_id()).get_name().to_lower_case()));
                player.get_carried_items().get_inventory().add(&Item::new_int_int(def.get_item_id(), def.get_amount()));
            } else {
                player.player_server_message(MessageType::QUEST, &cat!("You hammer the metal and make a ", player.get_world().get_server().get_entity_handler().get_item_def(def.get_item_id()).get_name().to_lower_case()));
                {
                    let mut x: i32 = 0;
                    while x < def.get_amount() {
                        player.get_carried_items().get_inventory().add(&Item::new_int_int(def.get_item_id(), 1));
                        x += 1;
                    }
                }
            }
            player.inc_exp(Skill::SMITHING().get().id().unwrap(), self.get_smithing_exp(item.get_catalog_id(), def.get_required_bars()), true);
            Functions::delay().await;
            Functions::updatebatch();
            if !Functions::ifinterrupted() && !Functions::isbatchcomplete() {
                self.batch_smithing(player, item, def).await;
            }
        })
    }
    pub fn first_menu<'a>(&'a self, item: &'a Item, player: &'a Player) -> Later<'a, i32> {
        Box::pin(async move {
            let mut option: i32 = 0;
            let options: List<Str> = List::<Str>::new();
            let max_item_id: i32 = 1289;
            if item.get_catalog_id() == ItemId::STEEL_BAR.id() {
                options.add_all(&Arrays::as_list(&arr!([s("Make Weapon"), s("Make Armour")])));
                options.add(&s("Make Missile Heads"));
                if MathUtil::max_unsigned(max_item_id, ItemId::NAILS.id()) == max_item_id {
                    options.add(&s("Make Nails"));
                }
                options.add(&s("Cancel"));
                let final_options: Array<Str> = Array::<Str>::new(options.size());
                option = Functions::multi(player, &options.to_array_in(&final_options)).await;
                if option == final_options.len() - 1 {
                    return -1;
                }
                if option > 1 {
                    if option == 2 && !options.contains(&s("Make Missile Heads")) {
                        option = 3;
                    }
                }
                return option;
            }
            if item.get_catalog_id() == ItemId::BRONZE_BAR.id() {
                options.add_all(&Arrays::as_list(&arr!([s("Make Weapon"), s("Make Armour")])));
                options.add(&s("Make Missile Heads"));
                if MathUtil::max_unsigned(max_item_id, ItemId::BRONZE_WIRE.id()) == max_item_id {
                    options.add(&s("Make Craft Item"));
                }
                options.add(&s("Cancel"));
                let final_options: Array<Str> = Array::<Str>::new(options.size());
                option = Functions::multi(player, &options.to_array_in(&final_options)).await;
                if option == final_options.len() - 1 {
                    return -1;
                }
                if option > 1 {
                    if option == 2 && !options.contains(&s("Make Missile Heads")) {
                        option = 3;
                    }
                }
                return option;
            }
            options.add_all(&Arrays::as_list(&arr!([s("Make Weapon"), s("Make Armour")])));
            options.add(&s("Make Missile Heads"));
            options.add(&s("Cancel"));
            let final_options: Array<Str> = Array::<Str>::new(options.size());
            option = Functions::multi(player, &options.to_array_in(&final_options)).await;
            if option == final_options.len() - 1 {
                return -1;
            }
            return option;
        })
    }
    pub fn second_menu<'a>(&'a self, item: &'a Item, player: &'a Player, first_type: i32) -> Later<'a, i32> {
        Box::pin(async move {
            let mut offset: i32 = 0;
            let options: List<Str> = List::<Str>::new();
            if first_type == 0 {
                player.message(&s("Choose a type of weapon to make"));
                options.add(&s("Dagger"));
                options.add(&s("Throwing Knife"));
                options.add_all(&Arrays::as_list(&arr!([s("Sword"), s("Axe"), s("Mace")])));
                let final_options: Array<Str> = Array::<Str>::new(options.size());
                let mut option: i32 = Functions::multi(player, &options.to_array_in(&final_options)).await;
                if option > 0 && !options.contains(&s("Throwing Knife")) {
                    option += 1;
                }
                return option;
            }
            offset += 5;
            if first_type == 1 {
                player.message(&s("Choose a type of armour to make"));
                let option: i32 = Functions::multi(player, &arr!([s("Helmet"), s("Shield"), s("Armour")])).await;
                if option < 0 {
                    return -1;
                }
                return offset + option;
            }
            offset += 3;
            if first_type == 2 {
                if !Functions::config().f().member_world.get() {
                    player.message(&s("This feature is members only"));
                    return -1;
                }
                let mut option: i32 = 0;
                if player.get_quest_stage(ServerConstantsQuests::TOURIST_TRAP) >= 8 || player.get_quest_stage(ServerConstantsQuests::TOURIST_TRAP) == -1 {
                    option = Functions::multi(player, &arr!([s("Make Arrow Heads."), s("Forge Dart Tips."), s("Cancel.")])).await;
                    if option == 2 {
                        return -1;
                    }
                } else {
                    option = Functions::multi(player, &arr!([s("Make Arrow Heads."), s("Cancel.")])).await;
                    if option == 2 {
                        return -1;
                    }
                }
                if option < 0 {
                    return -1;
                }
                return offset + option;
            }
            if first_type == 3 {
                if item.get_catalog_id() == ItemId::STEEL_BAR.id() {
                    self.make_nails(item, player);
                } else if item.get_catalog_id() == ItemId::BRONZE_BAR.id() {
                    self.make_wire(item, player).await;
                }
            }
            return -1;
        })
    }
    pub fn make_nails(&self, item: &Item, player: &Player) {
        if !Functions::can_receive(player, &Item::new(ItemId::NAILS.id())) {
            player.message(&s("Your client does not support the desired object"));
            return;
        }
        if player.get_skills().get_level(Skill::SMITHING().get().id().unwrap()) < 34 {
            player.message(&s("You need to be at least level 34 smithing to do that"));
            return;
        }
        if player.get_carried_items().get_inventory().count_id_2(ItemId::STEEL_BAR.id(), &Optional::of(&Some(false))) < 1 {
            player.player_server_message(MessageType::QUEST, &s("You need 1 bar of metal to make this item"));
            return;
        }
        Functions::thinkbubble(item);
        player.get_carried_items().remove(&Item::new(ItemId::STEEL_BAR.id()));
        player.player_server_message(MessageType::QUEST, &s("You hammer the metal and make some nails"));
        player.get_carried_items().get_inventory().add(&Item::new_int_int(ItemId::NAILS.id(), 2));
        player.inc_exp(Skill::SMITHING().get().id().unwrap(), 150, true);
    }
    pub fn make_wire<'a>(&'a self, item: &'a Item, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            player.message(&s("What sort of craft item do you want to make?"));
            let bronze_wire_option: i32 = Functions::multi(player, &arr!([s("Bronze Wire(1 bar)"), s("Cancel")])).await;
            if bronze_wire_option == 1 {
                return;
            }
            if !Functions::config().f().member_world.get() {
                player.message(&s("This feature is members only"));
                return;
            }
            if !Functions::can_receive(player, &Item::new(ItemId::BRONZE_WIRE.id())) {
                player.message(&s("Your client does not support the desired object"));
                return;
            }
            if player.get_skills().get_level(Skill::SMITHING().get().id().unwrap()) < 4 {
                player.message(&s("You need to be at least level 4 smithing to do that"));
                return;
            }
            if player.get_carried_items().get_inventory().count_id_2(ItemId::BRONZE_BAR.id(), &Optional::of(&Some(false))) < 1 {
                player.player_server_message(MessageType::QUEST, &s("You need 1 bar of metal to make this item"));
                return;
            }
            if bronze_wire_option == 0 {
                Functions::thinkbubble(item);
                player.get_carried_items().remove(&Item::new(ItemId::BRONZE_BAR.id()));
                player.player_server_message(MessageType::QUEST, &s("You hammer the Bronze Bar and make some bronze wire"));
                player.get_carried_items().get_inventory().add(&Item::new_int_int(ItemId::BRONZE_WIRE.id(), 1));
                player.inc_exp(Skill::SMITHING().get().id().unwrap(), 50, true);
            }
        })
    }
    pub fn choose_item<'a>(&'a self, player: &'a Player, second_type: i32) -> Later<'a, i32> {
        Box::pin(async move {
            if second_type == 0 {
                return 0;
            } else if second_type == 1 {
                if !Functions::config().f().member_world.get() {
                    player.message(&s("This feature is members only"));
                    return -1;
                }
                return 1;
            } else if second_type == 2 {
                return self.sword_choice(player).await;
            } else if second_type == 3 {
                return self.axe_choice(player).await;
            } else if second_type == 4 {
                return 9;
            } else if second_type == 5 {
                return self.helmet_choice(player).await;
            } else if second_type == 6 {
                return self.shield_choice(player).await;
            } else if second_type == 7 {
                return self.armour_choice(player).await;
            } else if second_type == 8 {
                return 18;
            } else if second_type == 9 {
                if player.get_quest_stage(ServerConstantsQuests::TOURIST_TRAP) >= 8 || player.get_quest_stage(ServerConstantsQuests::TOURIST_TRAP) == -1 {
                    return 20;
                }
            }
            return -1;
        })
    }
    pub fn sword_choice<'a>(&'a self, player: &'a Player) -> Later<'a, i32> {
        Box::pin(async move {
            player.message(&s("What sort of sword do you want to make?"));
            let option: i32 = Functions::multi(player, &arr!([s("Short sword"), s("Long sword (2 bars)"), s("Scimitar (2 bars)"), s("2-handed sword (3 bars)")])).await;
            if option == 0 {
                return 2;
            } else if option == 1 {
                return 3;
            } else if option == 2 {
                return 4;
            } else if option == 3 {
                return 5;
            }
            return -1;
        })
    }
    pub fn axe_choice<'a>(&'a self, player: &'a Player) -> Later<'a, i32> {
        Box::pin(async move {
            player.message(&s("What sort of axe do you want to make?"));
            let option: i32 = Functions::multi(player, &arr!([s("Hatchet"), s("Battle Axe (3 bars)")])).await;
            if option == 0 {
                return 6;
            } else if option == 1 {
                return 8;
            }
            return -1;
        })
    }
    pub fn helmet_choice<'a>(&'a self, player: &'a Player) -> Later<'a, i32> {
        Box::pin(async move {
            player.message(&s("What sort of helmet do you want to make?"));
            let option: i32 = Functions::multi(player, &arr!([s("Medium Helmet"), s("Large Helmet (2 bars)")])).await;
            if option == 0 {
                return 10;
            } else if option == 1 {
                return 11;
            }
            return -1;
        })
    }
    pub fn shield_choice<'a>(&'a self, player: &'a Player) -> Later<'a, i32> {
        Box::pin(async move {
            player.message(&s("What sort of shield do you want to make?"));
            let option: i32 = Functions::multi(player, &arr!([s("Square Shield (2 bars)"), s("Kite Shield (3 bars)")])).await;
            if option == 0 {
                return 12;
            } else if option == 1 {
                return 13;
            }
            return -1;
        })
    }
    pub fn armour_choice<'a>(&'a self, player: &'a Player) -> Later<'a, i32> {
        Box::pin(async move {
            player.message(&s("What sort of armour do you want to make?"));
            let chain_legs: bool = false;
            let options: List<Str> = List::<Str>::new();
            if chain_legs {
                options.add(&s("Chain mail legs (2 bars)"));
            }
            options.add(&s("Chain mail body (3 bars)"));
            options.add(&s("Plate mail body (5 bars)"));
            options.add(&s("Plate mail legs (3 bars)"));
            options.add(&s("Plated Skirt (3 bars)"));
            let final_options: Array<Str> = Array::<Str>::new(options.size());
            let mut option: i32 = Functions::multi(player, &options.to_array_in(&final_options)).await;
            if chain_legs && option >= 0 {
                if option == 0 {
                    return 21;
                } else {
                    option -= 1;
                }
            }
            if option == 0 {
                return 14;
            } else if option == 1 {
                return 15;
            } else if option == 2 {
                return 16;
            } else if option == 3 {
                return 17;
            } else {
            }
            return -1;
        })
    }
    pub fn get_count(&self, def: &ItemSmithingDef, item: &Item, player: &Player) -> i32 {
        let mut count: i32 = 1;
        return count;
    }
    pub fn get_smithing_exp(&self, bar_id: i32, bar_count: i32) -> i32 {
        let exps: Array<i32> = arr!([50, 100, 150, 200, 250, 300]);
        let type_: i32 = self.get_bar_type(bar_id);
        if type_ < 0 {
            return 0;
        }
        return exps.at(type_) * bar_count;
    }
    pub fn min_smithing_level(&self, bar_id: i32) -> i32 {
        let levels: Array<i32> = arr!([1, 15, 30, 50, 70, 85]);
        let type_: i32 = self.get_bar_type(bar_id);
        if type_ < 0 {
            return -1;
        }
        return levels.at(type_);
    }
    pub fn get_bar_type(&self, bar_id: i32) -> i32 {
        match ItemId::get_by_id(Some(bar_id)).checked() {
            ItemId::BRONZE_BAR => {
                return 0;
            }
            ItemId::IRON_BAR => {
                return 1;
            }
            ItemId::STEEL_BAR => {
                return 2;
            }
            ItemId::GOLD_BAR | ItemId::MITHRIL_BAR => {
                return 3;
            }
            ItemId::ADAMANTITE_BAR => {
                return 4;
            }
            ItemId::RUNITE_BAR => {
                return 5;
            }
            _ => {
            }
        }
        return -1;
    }
}
