// Translated from com.openrsc.server.plugins.authentic.skills.crafting.Crafting by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Crafting(CraftingFields): Obj, "com.openrsc.server.plugins.authentic.skills.crafting.Crafting" [UseInvTrigger, UseLocTrigger] {
        gems_that_fail: Array<i32>,
        items_furnance: Array<i32>,
        items_oven: Array<i32>,
    }
    methods {
        USE_INV_TRIGGER_ON_USE_INV: for<'b> fn(&'b Obj, &'b Player, Option<i32>, &'b Item, &'b Item) -> Later<'b, ()> = |this, player, inv_index, item1, item2| Crafting::of(this).on_use_inv(player, inv_index, item1, item2);
        USE_LOC_TRIGGER_ON_USE_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Item) -> Later<'b, ()> = |this, player, obj, item| Crafting::of(this).on_use_loc(player, obj, item);
        USE_INV_TRIGGER_BLOCK_USE_INV: fn(&Obj, &Player, Option<i32>, &Item, &Item) -> bool = |this, player, inv_index, item1, item2| Crafting::of(this).block_use_inv(player, inv_index, item1, item2);
        USE_LOC_TRIGGER_BLOCK_USE_LOC: fn(&Obj, &Player, &GameObject, &Item) -> bool = |this, player, obj, item| Crafting::of(this).block_use_loc(player, obj, item);
    }
}

impl Crafting {
    pub const ring: Str = s("ring");
    pub const Necklace: Str = s("Necklace");
    pub const amulet: Str = s("amulet");
    pub const Crown: Str = s("Crown");
    pub const Gold: Str = s("Gold");
    pub const Sapphire: Str = s("Sapphire");
    pub const Emerald: Str = s("Emerald");
    pub const Ruby: Str = s("Ruby");
    pub const Diamond: Str = s("Diamond");
    pub const Dragonstone: Str = s("Dragonstone");
    pub const Opal: Str = s("Opal");
    pub const dragonstone: Str = s("dragonstone");
    #[allow(non_snake_case)]
    pub fn goldMoulds() -> &'static Field<Map<Str, Mould>> {
        static_field!(Map<Str, Mould> = Builder::<Str, Mould>::new().put(&Crafting::ring, &Mould::new(&s("ring"), ItemId::RING_MOULD.id(), &s("You need a ring mould to make a gold ring"))).put(&Crafting::Necklace, &Mould::new(&s("Necklace"), ItemId::NECKLACE_MOULD.id(), &s("You need a necklace mould to make a gold necklace"))).put(&Crafting::amulet, &Mould::new(&s("amulet"), ItemId::AMULET_MOULD.id(), &s("You need an amulet mould to make a gold amulet"))).put(&Crafting::Crown, &Mould::new(&s("Crown"), ItemId::CROWN_MOULD.id(), &s("You need a crown mould to make a gold crown"))).build())
    }
    #[allow(non_snake_case)]
    pub fn silver_moulds() -> &'static Field<Array<i32>> {
        static_field!(Array<i32> = arr!([ItemId::HOLY_SYMBOL_MOULD.id(), ItemId::UNHOLY_SYMBOL_MOULD.id()]))
    }
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        self.f().gems_that_fail.set(arr!([ItemId::UNCUT_RED_TOPAZ.id(), ItemId::UNCUT_JADE.id(), ItemId::UNCUT_OPAL.id()]));
        self.f().items_furnance.set(arr!([ItemId::SILVER_BAR.id(), ItemId::GOLD_BAR.id(), ItemId::SODA_ASH.id(), ItemId::SAND.id(), ItemId::GOLD_BAR_FAMILYCREST.id()]));
        self.f().items_oven.set(arr!([ItemId::UNFIRED_POT.id(), ItemId::UNFIRED_PIE_DISH.id(), ItemId::UNFIRED_BOWL.id()]));
    }
    pub fn on_use_inv<'a>(&'a self, player: &'a Player, inv_index: Option<i32>, item1: &'a Item, item2: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            let item1_id: i32 = item1.get_catalog_id();
            let item2_id: i32 = item2.get_catalog_id();
            let carried_items: CarriedItems = player.get_carried_items();
            let inventory: Inventory = carried_items.get_inventory();
            if item1_id == ItemId::CHISEL.id() {
                self.do_cut_gem(player, item1, item2).await;
            } else if item2_id == ItemId::CHISEL.id() {
                self.do_cut_gem(player, item2, item1).await;
            } else if item1_id == ItemId::GLASSBLOWING_PIPE.id() {
                self.do_glass_blowing(player, item1, item2).await;
            } else if item2_id == ItemId::GLASSBLOWING_PIPE.id() {
                self.do_glass_blowing(player, item2, item1).await;
            } else if item1_id == ItemId::NEEDLE.id() {
                if item2_id == ItemId::TEDDY_HEAD.id() || item2_id == ItemId::TEDDY_BOTTOM.id() {
                    self.make_teddy(player, &inventory, &carried_items);
                } else {
                    self.make_leather(player, item1, item2).await;
                }
            } else if item2_id == ItemId::NEEDLE.id() {
                if item1_id == ItemId::TEDDY_HEAD.id() || item1_id == ItemId::TEDDY_BOTTOM.id() {
                    self.make_teddy(player, &inventory, &carried_items);
                } else {
                    self.make_leather(player, item2, item1).await;
                }
            } else if item1_id == ItemId::BALL_OF_WOOL.id() {
                self.use_wool(player, item1, item2).await;
            } else if item2_id == ItemId::BALL_OF_WOOL.id() {
                self.use_wool(player, item2, item1).await;
            } else if (item1_id == ItemId::BUCKET_OF_WATER.id() || item1_id == ItemId::JUG_OF_WATER.id()) && item2_id == ItemId::CLAY.id() {
                self.use_water(player, item1, item2).await;
            } else if (item2_id == ItemId::BUCKET_OF_WATER.id() || item2_id == ItemId::JUG_OF_WATER.id()) && item1_id == ItemId::CLAY.id() {
                self.use_water(player, item2, item1).await;
            } else if item1_id == ItemId::MOLTEN_GLASS.id() && item2_id == ItemId::LENS_MOULD.id() || item1_id == ItemId::LENS_MOULD.id() && item2_id == ItemId::MOLTEN_GLASS.id() {
                if Functions::get_quest_stage(player, ServerConstantsQuests::OBSERVATORY_QUEST) >= 0 && Functions::get_quest_stage(player, ServerConstantsQuests::OBSERVATORY_QUEST) < 5 {
                    Functions::say_3(player, &null(), &arr!([s("Perhaps I should speak to the professor first")])).await;
                    return;
                }
                if Functions::get_current_level(player, Skill::CRAFTING().get().id().unwrap()) < 10 {
                    player.message(&s("Sorry, you need a crafting level"));
                    player.message(&s("Of 10 or above to use this object"));
                }
                if carried_items.remove(&Item::new(ItemId::MOLTEN_GLASS.id())) > -1 {
                    player.message(&s("You pour the molten glass into the mould"));
                    player.message(&s("And clasp it together"));
                    player.message(&s("It produces a small convex glass disc"));
                    inventory.add(&Item::new(ItemId::LENS.id()));
                }
            } else {
                player.message(&s("Nothing interesting happens"));
            }
        })
    }
    pub fn make_teddy(&self, player: &Player, inventory: &Inventory, carried_items: &CarriedItems) {
        if inventory.has_in_inventory(ItemId::TEDDY_HEAD.id()) && inventory.has_in_inventory(ItemId::TEDDY_BOTTOM.id()) && inventory.has_in_inventory(ItemId::THREAD.id()) {
            if Functions::get_current_level(player, Skill::CRAFTING().get().id().unwrap()) < 15 {
                player.message(&s("You need level 15 crafting to fix the teddy"));
                return;
            }
            let stage: i32 = if player.get_cache().has_key(&s("miniquest_dwarf_youth_rescue")) { player.get_cache().get_int(&s("miniquest_dwarf_youth_rescue")) } else { -1 };
            if stage < 1 {
                player.message(&s("I'd better get these parts back to the kid"));
                return;
            }
            carried_items.remove(&Item::new(ItemId::TEDDY_HEAD.id()));
            carried_items.remove(&Item::new(ItemId::TEDDY_BOTTOM.id()));
            carried_items.remove(&Item::new(ItemId::THREAD.id()));
            carried_items.get_inventory().add(&Item::new(ItemId::TEDDY.id()));
            player.message(&s("You stitch together the teddy parts"));
        } else {
            player.message(&s("You need the two teddy halves and some thread"));
        }
    }
    pub fn on_use_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if !self.crafting_checks(obj, item, player) {
                return;
            }
            self.begin_crafting(item, player).await;
        })
    }
    pub fn crafting_checks(&self, obj: &GameObject, item: &Item, player: &Player) -> bool {
        if !self.crafting_type_checks(obj, item, player) {
            return false;
        }
        if item.get_item_status().get_noted() {
            return false;
        }
        if obj.get_location().obj().equals(&Point::location(399, 840).obj()) {
            if player.get_location().get_y() == 841 && !player.within_range_gameobject_int(obj, 2) && !player.within_range90_deg(obj, 2) {
                return false;
            }
        } else {
            if !player.within_range_gameobject_int(obj, 1) && !player.within_range90_deg(obj, 2) {
                return false;
            }
        }
        if item.get_catalog_id() == ItemId::SODA_ASH.id() || item.get_catalog_id() == ItemId::SAND.id() {
            if player.get_carried_items().get_inventory().count_id_2(ItemId::SODA_ASH.id(), &Optional::of(&Some(false))) < 1 {
                player.player_server_message(MessageType::QUEST, &s("You need some soda ash to make glass"));
                return false;
            } else if player.get_carried_items().get_inventory().count_id_2(ItemId::SAND.id(), &Optional::of(&Some(false))) < 1 {
                player.player_server_message(MessageType::QUEST, &s("You need some sand to make glass"));
                return false;
            }
        }
        return true;
    }
    pub fn crafting_type_checks(&self, obj: &GameObject, item: &Item, player: &Player) -> bool {
        let furnace: bool = obj.get_id() == SceneryId::FURNACE.id() || obj.get_id() == SceneryId::FURNACE_UNDERGROUND_PASS.id();
        let furnace_item: bool = DataConversions::in_array(&self.f().items_furnance.get(), item.get_catalog_id());
        let jewelry_bar: bool = item.get_catalog_id() == ItemId::SILVER_BAR.id() || item.get_catalog_id() == ItemId::GOLD_BAR.id();
        let pottery_oven: bool = obj.get_id() == SceneryId::POTTERY_OVEN.id();
        let pottery_item: bool = DataConversions::in_array(&self.f().items_oven.get(), item.get_catalog_id());
        let pottery_wheel: bool = obj.get_id() == SceneryId::POTTERY_WHEEL.id();
        let soft_clay: bool = item.get_catalog_id() == ItemId::SOFT_CLAY.id();
        return furnace && furnace_item || pottery_oven && pottery_item || pottery_wheel && soft_clay;
    }
    pub fn begin_crafting<'a>(&'a self, item: &'a Item, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            if item.get_catalog_id() == ItemId::SODA_ASH.id() || item.get_catalog_id() == ItemId::SAND.id() {
                self.do_glass_making(item, player).await;
                return;
            } else if DataConversions::in_array(&self.f().items_oven.get(), item.get_catalog_id()) {
                self.do_pottery_firing(item, player).await;
                return;
            }
            player.player_server_message(MessageType::QUEST, &s("what would you like to make"));
            let max_item_id: i32 = 1289;
            if item.get_catalog_id() == ItemId::GOLD_BAR.id() || item.get_catalog_id() == ItemId::GOLD_BAR_FAMILYCREST.id() {
                self.do_gold_jewelry(item, player).await;
            } else if item.get_catalog_id() == ItemId::SILVER_BAR.id() {
                self.do_silver_jewelry(item, player).await;
            } else if item.get_catalog_id() == ItemId::SOFT_CLAY.id() && MathUtil::max_unsigned(max_item_id, ItemId::UNFIRED_POT.id()) == max_item_id {
                self.do_pottery_molding(item, player).await;
            }
        })
    }
    pub fn do_gold_jewelry<'a>(&'a self, gold_bar_item: &'a Item, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            let mut def: ItemCraftingDef = null();
            def = self.get_desired_gold_crafting_authentic(gold_bar_item, player).await;
            if def.is_null() {
                return;
            }
            if def.f().item_id.get() == ItemId::NOTHING.id() {
                player.message(&s("You have no reason to make that item."));
                return;
            }
            let mut repeat: i32 = 1;
            Functions::startbatch(repeat);
            self.batch_gold_jewelry(player, gold_bar_item, &def).await;
        })
    }
    pub fn get_desired_gold_crafting_auto_detection<'a>(&'a self, item: &'a Item, player: &'a Player) -> Later<'a, ItemCraftingDef> {
        Box::pin(async move {
            let options: List<Str> = List::<Str>::new();
            let item_ids: List<Option<i32>> = List::<Option<i32>>::new();
            if player.get_carried_items().has_catalog_id(ItemId::CROWN_MOULD.id()) {
                if player.get_carried_items().has_catalog_id(ItemId::DRAGONSTONE.id()) {
                    options.add(&s("Dragonstone crown"));
                    item_ids.add(&Some(ItemId::DRAGONSTONE_CROWN.id()));
                }
                if player.get_carried_items().has_catalog_id(ItemId::DIAMOND.id()) {
                    options.add(&s("Diamond crown"));
                    item_ids.add(&Some(ItemId::DIAMOND_CROWN.id()));
                }
                if player.get_carried_items().has_catalog_id(ItemId::RUBY.id()) {
                    options.add(&s("Ruby crown"));
                    item_ids.add(&Some(ItemId::RUBY_CROWN.id()));
                }
                if player.get_carried_items().has_catalog_id(ItemId::EMERALD.id()) {
                    options.add(&s("Emerald crown"));
                    item_ids.add(&Some(ItemId::EMERALD_CROWN.id()));
                }
                if player.get_carried_items().has_catalog_id(ItemId::SAPPHIRE.id()) {
                    options.add(&s("Sapphire crown"));
                    item_ids.add(&Some(ItemId::SAPPHIRE_CROWN.id()));
                }
                options.add(&s("Gold crown"));
                item_ids.add(&Some(ItemId::GOLD_CROWN.id()));
            }
            if player.get_carried_items().has_catalog_id(ItemId::AMULET_MOULD.id()) {
                if player.get_carried_items().has_catalog_id(ItemId::DRAGONSTONE.id()) {
                    options.add(&s("Dragonstone amulet"));
                    item_ids.add(&Some(ItemId::UNSTRUNG_DRAGONSTONE_AMULET.id()));
                }
                if player.get_carried_items().has_catalog_id(ItemId::DIAMOND.id()) {
                    options.add(&s("Diamond amulet"));
                    item_ids.add(&Some(ItemId::UNSTRUNG_DIAMOND_AMULET.id()));
                }
                if player.get_carried_items().has_catalog_id(ItemId::RUBY.id()) {
                    options.add(&s("Ruby amulet"));
                    item_ids.add(&Some(ItemId::UNSTRUNG_RUBY_AMULET.id()));
                }
                if player.get_carried_items().has_catalog_id(ItemId::EMERALD.id()) {
                    options.add(&s("Emerald amulet"));
                    item_ids.add(&Some(ItemId::UNSTRUNG_EMERALD_AMULET.id()));
                }
                if player.get_carried_items().has_catalog_id(ItemId::SAPPHIRE.id()) {
                    options.add(&s("Sapphire amulet"));
                    item_ids.add(&Some(ItemId::UNSTRUNG_SAPPHIRE_AMULET.id()));
                }
                options.add(&s("Gold amulet"));
                item_ids.add(&Some(ItemId::UNSTRUNG_GOLD_AMULET.id()));
            }
            if player.get_carried_items().has_catalog_id(ItemId::NECKLACE_MOULD.id()) {
                if player.get_carried_items().has_catalog_id(ItemId::DRAGONSTONE.id()) {
                    options.add(&s("Dragonstone necklace"));
                    item_ids.add(&Some(ItemId::DRAGONSTONE_NECKLACE.id()));
                }
                if player.get_carried_items().has_catalog_id(ItemId::DIAMOND.id()) {
                    options.add(&s("Diamond necklace"));
                    item_ids.add(&Some(ItemId::DIAMOND_NECKLACE.id()));
                }
                if player.get_carried_items().has_catalog_id(ItemId::RUBY.id()) {
                    options.add(&s("Ruby necklace"));
                    item_ids.add(&Some(ItemId::RUBY_NECKLACE.id()));
                }
                if player.get_carried_items().has_catalog_id(ItemId::EMERALD.id()) {
                    options.add(&s("Emerald necklace"));
                    item_ids.add(&Some(ItemId::EMERALD_NECKLACE.id()));
                }
                if player.get_carried_items().has_catalog_id(ItemId::SAPPHIRE.id()) {
                    options.add(&s("Sapphire necklace"));
                    item_ids.add(&Some(ItemId::SAPPHIRE_NECKLACE.id()));
                }
                options.add(&s("Gold necklace"));
                item_ids.add(&Some(ItemId::GOLD_NECKLACE.id()));
            }
            if player.get_carried_items().has_catalog_id(ItemId::RING_MOULD.id()) {
                if player.get_carried_items().has_catalog_id(ItemId::DRAGONSTONE.id()) {
                    options.add(&s("Dragonstone ring"));
                    item_ids.add(&Some(ItemId::DRAGONSTONE_RING.id()));
                }
                if player.get_carried_items().has_catalog_id(ItemId::DIAMOND.id()) {
                    options.add(&s("Diamond ring"));
                    item_ids.add(&Some(ItemId::DIAMOND_RING.id()));
                }
                if player.get_carried_items().has_catalog_id(ItemId::RUBY.id()) {
                    options.add(&s("Ruby ring"));
                    item_ids.add(&Some(ItemId::RUBY_RING.id()));
                }
                if player.get_carried_items().has_catalog_id(ItemId::EMERALD.id()) {
                    options.add(&s("Emerald ring"));
                    item_ids.add(&Some(ItemId::EMERALD_RING.id()));
                }
                if player.get_carried_items().has_catalog_id(ItemId::SAPPHIRE.id()) {
                    options.add(&s("Sapphire ring"));
                    item_ids.add(&Some(ItemId::SAPPHIRE_RING.id()));
                }
                if player.get_carried_items().has_catalog_id(ItemId::OPAL.id()) {
                    options.add(&s("Opal ring"));
                    item_ids.add(&Some(ItemId::OPAL_RING.id()));
                }
                options.add(&s("Gold ring"));
                item_ids.add(&Some(ItemId::GOLD_RING.id()));
            }
            Functions::thinkbubble(&Item::new(ItemId::GOLD_BAR.id()));
            if options.size() == 0 {
                player.player_server_message(MessageType::QUEST, &s("You do not have any moulds...!"));
                return null();
            }
            let final_options: Array<Str> = Array::<Str>::new(i32::min(options.size(), player.get_client_limitations().f().max_dialogue_options.get()));
            System::arraycopy(&options.to_array(), 0, &final_options, 0, i32::min(final_options.len(), options.size()));
            let menu: i32 = Functions::multi(player, &final_options).await;
            if menu < 0 || menu > final_options.len() {
                return null();
            }
            return player.get_world().get_server().get_entity_handler().get_crafting_def(item_ids.get(menu).unwrap());
        })
    }
    pub fn get_desired_gold_crafting_authentic<'a>(&'a self, item: &'a Item, player: &'a Player) -> Later<'a, ItemCraftingDef> {
        Box::pin(async move {
            let mut options: Array<Str> = null();
            options = arr!([Crafting::ring, Crafting::Necklace, Crafting::amulet]);
            Functions::thinkbubble(&Item::new(ItemId::GOLD_BAR.id()));
            let shape_selection: i32 = Functions::multi(player, &options).await;
            if shape_selection < 0 || shape_selection > options.len() - 1 {
                return null();
            }
            let jewelry_shape: Str = options.at(shape_selection);
            if !self.has_required_mould(player, &jewelry_shape) {
                return null();
            }
            let mut gem_used: bool = false;
            {
                player.player_server_message(MessageType::QUEST, &cat!("Would you like to put a gem in the ", jewelry_shape.to_lower_case(), "?"));
                options = arr!([s("Yes"), s("No")]);
                let gem_used_option: i32 = Functions::multi(player, &options).await;
                if gem_used_option == -1 {
                    return null();
                }
                gem_used = gem_used_option == 0;
            }
            options = arr!([Crafting::Sapphire, Crafting::Emerald, Crafting::Ruby, Crafting::Diamond]);
            if Functions::config().f().member_world.get() {
                options = arr!([Crafting::Sapphire, Crafting::Emerald, Crafting::Ruby, Crafting::Diamond, Crafting::dragonstone]);
                if jewelry_shape.equals(&Crafting::Necklace) {
                    options.set(4, Crafting::Dragonstone);
                }
            }
            let mut gem: Str = Crafting::Gold;
            if gem_used {
                player.player_server_message(MessageType::QUEST, &cat!("what sort of gem do you want to put in the ", jewelry_shape, "?"));
                let gem_multi_selection: i32 = Functions::multi(player, &options).await;
                if gem_multi_selection < 0 || gem_multi_selection > options.len() {
                    return null();
                }
                gem = options.at(gem_multi_selection);
            }
            return self.get_crafting_def_by_shape_and_gem(player, &jewelry_shape, &gem);
        })
    }
    pub fn get_crafting_def_by_shape_and_gem(&self, player: &Player, shape: &Str, gem: &Str) -> ItemCraftingDef {
        let mut crafting_product_item_id: i32 = -1;
        match shape.str() {
            "ring" => {
                match gem.str() {
                    "Gold" => {
                        crafting_product_item_id = ItemId::GOLD_RING.id();
                    }
                    "Sapphire" => {
                        crafting_product_item_id = ItemId::SAPPHIRE_RING.id();
                    }
                    "Emerald" => {
                        crafting_product_item_id = ItemId::EMERALD_RING.id();
                    }
                    "Ruby" => {
                        crafting_product_item_id = ItemId::RUBY_RING.id();
                    }
                    "Diamond" => {
                        crafting_product_item_id = ItemId::DIAMOND_RING.id();
                    }
                    "Dragonstone" | "dragonstone" => {
                        crafting_product_item_id = ItemId::DRAGONSTONE_RING.id();
                    }
                    "Opal" => {
                        crafting_product_item_id = ItemId::OPAL_RING.id();
                    }
                    _ => {}
                }
            }
            "Necklace" => {
                match gem.str() {
                    "Gold" => {
                        crafting_product_item_id = ItemId::GOLD_NECKLACE.id();
                    }
                    "Sapphire" => {
                        crafting_product_item_id = ItemId::SAPPHIRE_NECKLACE.id();
                    }
                    "Emerald" => {
                        crafting_product_item_id = ItemId::EMERALD_NECKLACE.id();
                    }
                    "Ruby" => {
                        crafting_product_item_id = ItemId::RUBY_NECKLACE.id();
                    }
                    "Diamond" => {
                        crafting_product_item_id = ItemId::DIAMOND_NECKLACE.id();
                    }
                    "Dragonstone" | "dragonstone" => {
                        crafting_product_item_id = ItemId::DRAGONSTONE_NECKLACE.id();
                    }
                    _ => {}
                }
            }
            "amulet" => {
                match gem.str() {
                    "Gold" => {
                        crafting_product_item_id = ItemId::UNSTRUNG_GOLD_AMULET.id();
                    }
                    "Sapphire" => {
                        crafting_product_item_id = ItemId::UNSTRUNG_SAPPHIRE_AMULET.id();
                    }
                    "Emerald" => {
                        crafting_product_item_id = ItemId::UNSTRUNG_EMERALD_AMULET.id();
                    }
                    "Ruby" => {
                        crafting_product_item_id = ItemId::UNSTRUNG_RUBY_AMULET.id();
                    }
                    "Diamond" => {
                        crafting_product_item_id = ItemId::UNSTRUNG_DIAMOND_AMULET.id();
                    }
                    "Dragonstone" | "dragonstone" => {
                        crafting_product_item_id = ItemId::UNSTRUNG_DRAGONSTONE_AMULET.id();
                    }
                    _ => {}
                }
            }
            "Crown" => {
                match gem.str() {
                    "Gold" => {
                        crafting_product_item_id = ItemId::GOLD_CROWN.id();
                    }
                    "Sapphire" => {
                        crafting_product_item_id = ItemId::SAPPHIRE_CROWN.id();
                    }
                    "Emerald" => {
                        crafting_product_item_id = ItemId::EMERALD_CROWN.id();
                    }
                    "Ruby" => {
                        crafting_product_item_id = ItemId::RUBY_CROWN.id();
                    }
                    "Diamond" => {
                        crafting_product_item_id = ItemId::DIAMOND_CROWN.id();
                    }
                    "Dragonstone" | "dragonstone" => {
                        crafting_product_item_id = ItemId::DRAGONSTONE_CROWN.id();
                    }
                    _ => {}
                }
            }
            _ => {
                return null();
            }
        }
        return player.get_world().get_server().get_entity_handler().get_crafting_def(crafting_product_item_id);
    }
    pub fn has_required_mould(&self, player: &Player, jewelry_shape: &Str) -> bool {
        if player.get_carried_items().get_inventory().count_id_2(Crafting::goldMoulds().get().get(jewelry_shape).f().item_id.get(), &Optional::of(&Some(false))) < 1 {
            player.player_server_message(MessageType::QUEST, &Crafting::goldMoulds().get().get(jewelry_shape).f().fail_string.get());
            return false;
        }
        return true;
    }
    pub fn batch_gold_jewelry<'a>(&'a self, player: &'a Player, item: &'a Item, def: &'a ItemCraftingDef) -> Later<'a, ()> {
        Box::pin(async move {
            if !Functions::can_receive(player, &Item::new(def.get_item_id())) {
                player.message(&s("Your client does not support the desired object"));
                return;
            }
            if player.get_skills().get_level(Skill::CRAFTING().get().id().unwrap()) < def.get_req_level() {
                player.player_server_message(MessageType::QUEST, &cat!("You need a crafting skill of level ", def.get_req_level(), " to make this"));
                return;
            }
            if self.check_fatigue(player) {
                return;
            }
            let gold_bar: Item = player.get_carried_items().get_inventory().get(player.get_carried_items().get_inventory().get_last_index_by_id_2(item.get_catalog_id(), &Optional::of(&Some(false))));
            if gold_bar.is_null() {
                player.message(&s("You don't have a gold bar."));
                return;
            }
            let mut result: Item = null();
            if gold_bar.get_catalog_id() == ItemId::GOLD_BAR_FAMILYCREST.id() && def.get_item_id() == ItemId::RUBY_RING.id() {
                result = Item::new_int_int(ItemId::RUBY_RING_FAMILYCREST.id(), 1);
            } else if gold_bar.get_catalog_id() == ItemId::GOLD_BAR_FAMILYCREST.id() && def.get_item_id() == ItemId::RUBY_NECKLACE.id() {
                result = Item::new_int_int(ItemId::RUBY_NECKLACE_FAMILYCREST.id(), 1);
            } else {
                result = Item::new_int_int(def.get_item_id(), 1);
            }
            let mut gem_item: Item = null();
            if def.get_req_gem() != ItemId::NOTHING.id() {
                gem_item = player.get_carried_items().get_inventory().get(player.get_carried_items().get_inventory().get_last_index_by_id_2(def.get_req_gem(), &Optional::of(&Some(false))));
                if gem_item.is_null() {
                    self.tell_player_no_gem(player, def);
                    return;
                }
            }
            Functions::delay().await;
            self.tell_player_successfully_produced_crafting_product(player, def);
            player.get_carried_items().remove(&gold_bar);
            if def.get_req_gem() != ItemId::NOTHING.id() {
                player.get_carried_items().remove(&Item::new(def.get_req_gem()));
            }
            player.get_carried_items().get_inventory().add(&result);
            player.inc_exp(Skill::CRAFTING().get().id().unwrap(), def.get_exp(), true);
            Functions::updatebatch();
            if !Functions::ifinterrupted() && !Functions::isbatchcomplete() {
                Functions::delay().await;
                self.batch_gold_jewelry(player, item, def).await;
            }
        })
    }
    pub fn tell_player_successfully_produced_crafting_product(&self, player: &Player, def: &ItemCraftingDef) {
        match ItemId::get_by_id(Some(def.get_item_id())).checked() {
            ItemId::GOLD_RING => {
                player.player_server_message(MessageType::QUEST, &s("You make a gold ring"));
                return;
            }
            ItemId::GOLD_NECKLACE => {
                player.player_server_message(MessageType::QUEST, &s("You make a gold necklace"));
                return;
            }
            ItemId::UNSTRUNG_GOLD_AMULET => {
                player.player_server_message(MessageType::QUEST, &s("You make a gold amulet"));
                return;
            }
            ItemId::GOLD_CROWN => {
                player.player_server_message(MessageType::QUEST, &s("You make a gold crown"));
                return;
            }
            ItemId::SAPPHIRE_RING => {
                player.player_server_message(MessageType::QUEST, &s("You make a Sapphire ring"));
                return;
            }
            ItemId::SAPPHIRE_NECKLACE => {
                player.player_server_message(MessageType::QUEST, &s("You make a Sapphire necklace"));
                return;
            }
            ItemId::UNSTRUNG_SAPPHIRE_AMULET => {
                player.player_server_message(MessageType::QUEST, &s("You make a Sapphire amulet"));
                return;
            }
            ItemId::SAPPHIRE_CROWN => {
                player.player_server_message(MessageType::QUEST, &s("You make a Sapphire crown"));
                return;
            }
            ItemId::EMERALD_RING => {
                player.player_server_message(MessageType::QUEST, &s("You make an Emerald ring"));
                return;
            }
            ItemId::EMERALD_NECKLACE => {
                player.player_server_message(MessageType::QUEST, &s("You make an Emerald necklace"));
                return;
            }
            ItemId::UNSTRUNG_EMERALD_AMULET => {
                player.player_server_message(MessageType::QUEST, &s("You make an Emerald amulet"));
                return;
            }
            ItemId::EMERALD_CROWN => {
                player.player_server_message(MessageType::QUEST, &s("You make an Emerald crown"));
                return;
            }
            ItemId::RUBY_RING => {
                player.player_server_message(MessageType::QUEST, &s("You make a ruby ring"));
                return;
            }
            ItemId::RUBY_NECKLACE => {
                player.player_server_message(MessageType::QUEST, &s("You make a ruby necklace"));
                return;
            }
            ItemId::UNSTRUNG_RUBY_AMULET => {
                player.player_server_message(MessageType::QUEST, &s("You make a ruby amulet"));
                return;
            }
            ItemId::RUBY_CROWN => {
                player.player_server_message(MessageType::QUEST, &s("You make a ruby crown"));
                return;
            }
            ItemId::DIAMOND_RING => {
                player.player_server_message(MessageType::QUEST, &s("You make a diamond ring"));
                return;
            }
            ItemId::DIAMOND_NECKLACE => {
                player.player_server_message(MessageType::QUEST, &s("You make a diamond necklace"));
                return;
            }
            ItemId::UNSTRUNG_DIAMOND_AMULET => {
                player.player_server_message(MessageType::QUEST, &s("You make a diamond amulet"));
                return;
            }
            ItemId::DIAMOND_CROWN => {
                player.player_server_message(MessageType::QUEST, &s("You make a diamond crown"));
                return;
            }
            ItemId::DRAGONSTONE_RING => {
                player.player_server_message(MessageType::QUEST, &s("You make a dragonstone ring"));
                return;
            }
            ItemId::DRAGONSTONE_NECKLACE => {
                player.player_server_message(MessageType::QUEST, &s("You make a dragonstone necklace"));
                return;
            }
            ItemId::UNSTRUNG_DRAGONSTONE_AMULET => {
                player.player_server_message(MessageType::QUEST, &s("You make a dragonstone amulet"));
                return;
            }
            ItemId::DRAGONSTONE_CROWN => {
                player.player_server_message(MessageType::QUEST, &s("You make a dragonstone crown"));
                return;
            }
            ItemId::OPAL_RING => {
                player.player_server_message(MessageType::QUEST, &s("You make an opal ring"));
                return;
            }
            _ => {
                player.player_server_message(MessageType::QUEST, &s("Programmer has not defined a message for successfully crafting this product."));
                player.player_server_message(MessageType::QUEST, &s("Please report this."));
            }
        }
    }
    pub fn tell_player_no_gem(&self, player: &Player, def: &ItemCraftingDef) {
        match ItemId::get_by_id(Some(def.get_item_id())).checked() {
            ItemId::SAPPHIRE_RING => {
                player.player_server_message(MessageType::QUEST, &s("You do not have a cut sapphire to make a sapphire ring"));
                return;
            }
            ItemId::SAPPHIRE_NECKLACE => {
                player.player_server_message(MessageType::QUEST, &s("You do not have a cut sapphire to make a sapphire necklace"));
                return;
            }
            ItemId::UNSTRUNG_SAPPHIRE_AMULET => {
                player.player_server_message(MessageType::QUEST, &s("You do not have a cut sapphire to make a sapphire amulet"));
                return;
            }
            ItemId::SAPPHIRE_CROWN => {
                player.player_server_message(MessageType::QUEST, &s("You do not have a cut sapphire to make a sapphire crown"));
                return;
            }
            ItemId::EMERALD_RING => {
                player.player_server_message(MessageType::QUEST, &s("You do not have a cut Emerald to make a Emerald ring"));
                return;
            }
            ItemId::EMERALD_NECKLACE => {
                player.player_server_message(MessageType::QUEST, &s("You do not have a cut Emerald to make a Emerald necklace"));
                return;
            }
            ItemId::UNSTRUNG_EMERALD_AMULET => {
                player.player_server_message(MessageType::QUEST, &s("You do not have a cut Emerald to make a Emerald amulet"));
                return;
            }
            ItemId::EMERALD_CROWN => {
                player.player_server_message(MessageType::QUEST, &s("You do not have a cut Emerald to make a Emerald crown"));
                return;
            }
            ItemId::RUBY_RING => {
                player.player_server_message(MessageType::QUEST, &s("You do not have a cut ruby to make a ruby ring"));
                return;
            }
            ItemId::RUBY_NECKLACE => {
                player.player_server_message(MessageType::QUEST, &s("You do not have a cut ruby to make a ruby necklace"));
                return;
            }
            ItemId::UNSTRUNG_RUBY_AMULET => {
                player.player_server_message(MessageType::QUEST, &s("You do not have a cut ruby to make a ruby amulet"));
                return;
            }
            ItemId::RUBY_CROWN => {
                player.player_server_message(MessageType::QUEST, &s("You do not have a cut ruby to make a ruby crown"));
                return;
            }
            ItemId::DIAMOND_RING => {
                player.player_server_message(MessageType::QUEST, &s("You do not have a cut diamond to make a diamond ring"));
                return;
            }
            ItemId::DIAMOND_NECKLACE => {
                player.player_server_message(MessageType::QUEST, &s("You do not have a cut diamond to make a diamond necklace"));
                return;
            }
            ItemId::UNSTRUNG_DIAMOND_AMULET => {
                player.player_server_message(MessageType::QUEST, &s("You do not have a cut diamond to make a diamond amulet"));
                return;
            }
            ItemId::DIAMOND_CROWN => {
                player.player_server_message(MessageType::QUEST, &s("You do not have a cut diamond to make a diamond crown"));
                return;
            }
            ItemId::DRAGONSTONE_RING => {
                player.player_server_message(MessageType::QUEST, &s("You do not have a cut dragonstone to make a dragonstone ring"));
                return;
            }
            ItemId::DRAGONSTONE_NECKLACE => {
                player.player_server_message(MessageType::QUEST, &s("You do not have a cut dragonstone to make a dragonstone necklace"));
                return;
            }
            ItemId::UNSTRUNG_DRAGONSTONE_AMULET => {
                player.player_server_message(MessageType::QUEST, &s("You do not have a dragonstone to make a dragonstone amulet"));
                return;
            }
            ItemId::DRAGONSTONE_CROWN => {
                player.player_server_message(MessageType::QUEST, &s("You do not have a cut dragonstone to make a dragonstone crown"));
                return;
            }
            ItemId::OPAL_RING => {
                player.player_server_message(MessageType::QUEST, &s("You do not have a cut opal to make an opal ring"));
                return;
            }
            _ => {
                player.player_server_message(MessageType::QUEST, &s("Programmer has not defined a message for failing to have the required gem."));
                player.player_server_message(MessageType::QUEST, &s("Please report this."));
                return;
            }
        }
    }
    pub fn do_silver_jewelry<'a>(&'a self, item: &'a Item, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            let reply: Shared<Str> = Shared::<Str>::new();
            let options: List<Str> = List::<Str>::new();
            options.add_all(&Arrays::as_list(&arr!([s("Holy Symbol of Saradomin")])));
            let max_item_id: i32 = 1289;
            let jewelry_id: i32 = ItemId::UNSTRUNG_UNHOLY_SYMBOL_OF_ZAMORAK.id();
            if MathUtil::max_unsigned(max_item_id, jewelry_id) == max_item_id {
                options.add(&s("Unholy symbol of Zamorak"));
            }
            let final_options: Array<Str> = Array::<Str>::new(options.size());
            let type_: i32 = Functions::multi(player, &options.to_array_in(&final_options)).await;
            if type_ < 0 || type_ > final_options.len() {
                return;
            }
            reply.set(&final_options.at(type_));
            let results: Array<i32> = arr!([ItemId::UNSTRUNG_HOLY_SYMBOL_OF_SARADOMIN.id(), ItemId::UNSTRUNG_UNHOLY_SYMBOL_OF_ZAMORAK.id()]);
            if player.get_carried_items().get_inventory().count_id_2(Crafting::silver_moulds().get().at(type_), &Optional::of(&Some(false))) <= 0 {
                player.message(&cat!("You need a ", player.get_world().get_server().get_entity_handler().get_item_def(Crafting::silver_moulds().get().at(type_)).get_name(), " to make a ", reply.get(), "!"));
                return;
            }
            let mut repeat: i32 = 1;
            Functions::startbatch(repeat);
            self.batch_silver_jewelry(player, item, &results, type_, &reply).await;
        })
    }
    pub fn batch_silver_jewelry<'a>(&'a self, player: &'a Player, item: &'a Item, results: &'a Array<i32>, type_: i32, reply: &'a Shared<Str>) -> Later<'a, ()> {
        Box::pin(async move {
            let result: Item = Item::new(results.at(type_));
            if !Functions::can_receive(player, &result) {
                player.message(&s("Your client does not support the desired object"));
                return;
            }
            if player.get_skills().get_level(Skill::CRAFTING().get().id().unwrap()) < 16 {
                player.player_server_message(MessageType::QUEST, &s("You need a crafting skill of level 16 to make this"));
                return;
            }
            if self.check_fatigue(player) {
                return;
            }
            let silver_mould: Item = player.get_carried_items().get_inventory().get(player.get_carried_items().get_inventory().get_last_index_by_id_2(Crafting::silver_moulds().get().at(type_), &Optional::of(&Some(false))));
            if silver_mould.is_null() {
                player.message(&cat!("You need a ", player.get_world().get_server().get_entity_handler().get_item_def(Crafting::silver_moulds().get().at(type_)).get_name(), " to make a ", reply.get(), "!"));
                return;
            }
            let silver: Item = player.get_carried_items().get_inventory().get(player.get_carried_items().get_inventory().get_last_index_by_id_2(item.get_catalog_id(), &Optional::of(&Some(false))));
            if silver.is_null() {
                return;
            }
            Functions::thinkbubble(&silver);
            player.get_carried_items().remove(&silver);
            Functions::delay_1(2).await;
            player.player_server_message(MessageType::QUEST, &cat!("You make a ", result.get_def(&player.get_world()).get_name()));
            player.get_carried_items().get_inventory().add(&result);
            player.inc_exp(Skill::CRAFTING().get().id().unwrap(), 200, true);
            Functions::updatebatch();
            if !Functions::ifinterrupted() && !Functions::isbatchcomplete() {
                Functions::delay().await;
                self.batch_silver_jewelry(player, item, results, type_, reply).await;
            }
        })
    }
    pub fn do_pottery_molding<'a>(&'a self, item: &'a Item, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            let options: List<Str> = List::<Str>::new();
            options.add_all(&Arrays::as_list(&arr!([s("Pie dish"), s("Pot")])));
            let max_item_id: i32 = 1289;
            let bowl_id: i32 = ItemId::UNFIRED_BOWL.id();
            if MathUtil::max_unsigned(max_item_id, bowl_id) == max_item_id {
                options.add(&s("Bowl"));
            }
            let final_options: Array<Str> = Array::<Str>::new(options.size());
            let type_: i32 = Functions::multi(player, &options.to_array_in(&final_options)).await;
            if type_ < 0 || type_ > final_options.len() {
                return;
            }
            let mut req_lvl: i32 = 0;
            let mut exp: i32 = 0;
            let mut result: Item = null();
            let msg: Shared<Str> = Shared::<Str>::new();
            match type_ {
                1 => {
                    result = Item::new_int_int(ItemId::UNFIRED_POT.id(), 1);
                    req_lvl = 1;
                    exp = 25;
                    msg.set(&s("a pot"));
                }
                0 => {
                    result = Item::new_int_int(ItemId::UNFIRED_PIE_DISH.id(), 1);
                    req_lvl = 4;
                    exp = 60;
                    msg.set(&s("pie dishes"));
                }
                2 => {
                    result = Item::new_int_int(ItemId::UNFIRED_BOWL.id(), 1);
                    req_lvl = 7;
                    exp = 40;
                    msg.set(&s("a bowl"));
                }
                _ => {
                    player.message(&s("Nothing interesting happens"));
                    return;
                }
            }
            let mut repeat: i32 = 1;
            Functions::startbatch(repeat);
            self.batch_pottery_moulding(player, item, req_lvl, &result, &msg, exp).await;
        })
    }
    pub fn batch_pottery_moulding<'a>(&'a self, player: &'a Player, item: &'a Item, req_lvl: i32, result: &'a Item, msg: &'a Shared<Str>, exp: i32) -> Later<'a, ()> {
        Box::pin(async move {
            if !Functions::can_receive(player, result) {
                player.message(&s("Your client does not support the desired object"));
                return;
            }
            if player.get_skills().get_level(Skill::CRAFTING().get().id().unwrap()) < req_lvl {
                player.player_server_message(MessageType::QUEST, &cat!("You need to have a crafting of level ", req_lvl, " or higher to make ", msg.get()));
                return;
            }
            if self.check_fatigue(player) {
                return;
            }
            let soft_clay: Item = player.get_carried_items().get_inventory().get(player.get_carried_items().get_inventory().get_last_index_by_id_2(item.get_catalog_id(), &Optional::of(&Some(false))));
            if soft_clay.is_null() {
                return;
            }
            Functions::delay().await;
            player.get_carried_items().remove(&soft_clay);
            Functions::thinkbubble(&soft_clay);
            player.player_server_message(MessageType::QUEST, &cat!("you make the clay into a ", self.pottery_item_name(&result.get_def(&player.get_world()).get_name())));
            player.get_carried_items().get_inventory().add(result);
            player.inc_exp(Skill::CRAFTING().get().id().unwrap(), exp, true);
            Functions::updatebatch();
            if !Functions::ifinterrupted() && !Functions::isbatchcomplete() {
                Functions::delay().await;
                self.batch_pottery_moulding(player, item, req_lvl, result, msg, exp).await;
            }
        })
    }
    pub fn do_pottery_firing<'a>(&'a self, item: &'a Item, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            let mut req_lvl: i32 = 0;
            let mut xp: i32 = 0;
            let mut result: Item = null();
            let msg: Shared<Str> = Shared::<Str>::new();
            match ItemId::get_by_id(Some(item.get_catalog_id())).checked() {
                ItemId::UNFIRED_POT => {
                    result = Item::new_int_int(ItemId::POT.id(), 1);
                    req_lvl = 1;
                    xp = 25;
                    msg.set(&s("a pot"));
                }
                ItemId::UNFIRED_PIE_DISH => {
                    result = Item::new_int_int(ItemId::PIE_DISH.id(), 1);
                    req_lvl = 4;
                    xp = 40;
                    msg.set(&s("pie dishes"));
                }
                ItemId::UNFIRED_BOWL => {
                    result = Item::new_int_int(ItemId::BOWL.id(), 1);
                    req_lvl = 7;
                    xp = 60;
                    msg.set(&s("a bowl"));
                }
                _ => {
                    player.message(&s("Nothing interesting happens"));
                    return;
                }
            }
            let exp: i32 = xp;
            let mut repeat: i32 = 1;
            Functions::startbatch(repeat);
            self.batch_pottery_firing(player, item, req_lvl, &result, &msg, exp).await;
        })
    }
    pub fn batch_pottery_firing<'a>(&'a self, player: &'a Player, item: &'a Item, req_lvl: i32, result: &'a Item, msg: &'a Shared<Str>, exp: i32) -> Later<'a, ()> {
        Box::pin(async move {
            if !Functions::can_receive(player, result) {
                player.message(&s("Your client does not support the desired object"));
                return;
            }
            if player.get_skills().get_level(Skill::CRAFTING().get().id().unwrap()) < req_lvl {
                player.player_server_message(MessageType::QUEST, &cat!("You need to have a crafting of level ", req_lvl, " or higher to make ", msg.get()));
                return;
            }
            if self.check_fatigue(player) {
                return;
            }
            let unfired_clay: Item = player.get_carried_items().get_inventory().get(player.get_carried_items().get_inventory().get_last_index_by_id_2(item.get_catalog_id(), &Optional::of(&Some(false))));
            if unfired_clay.is_null() {
                return;
            }
            Functions::thinkbubble(&unfired_clay);
            let pottery_item: Str = self.pottery_item_name(&item.get_def(&player.get_world()).get_name());
            player.player_server_message(MessageType::QUEST, &cat!("You put the ", pottery_item, " in the oven"));
            player.get_carried_items().remove(&unfired_clay);
            Functions::delay_1(3).await;
            if Formulae::crack_pot(req_lvl, player.get_skills().get_level(Skill::CRAFTING().get().id().unwrap())) {
                player.player_server_message(MessageType::QUEST, &cat!("The ", pottery_item, " cracks in the oven, you throw it away."));
            } else {
                player.player_server_message(MessageType::QUEST, &cat!("the ", pottery_item, " hardens in the oven"));
                Functions::delay_1(3).await;
                let mut finished_pottery_item: Str = result.get_def(&player.get_world()).get_name().to_lower_case();
                if finished_pottery_item.equals(&s("pie dish")) {
                    finished_pottery_item = s("dish");
                }
                player.player_server_message(MessageType::QUEST, &cat!("You remove a ", finished_pottery_item, " from the oven"));
                player.get_carried_items().get_inventory().add(result);
                player.inc_exp(Skill::CRAFTING().get().id().unwrap(), exp, true);
            }
            Functions::updatebatch();
            if !Functions::ifinterrupted() && !Functions::isbatchcomplete() {
                Functions::delay().await;
                self.batch_pottery_firing(player, item, req_lvl, result, msg, exp).await;
            }
        })
    }
    pub fn do_glass_making<'a>(&'a self, item: &'a Item, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            let other_item: i32 = if item.get_catalog_id() == ItemId::SAND.id() { ItemId::SODA_ASH.id() } else { ItemId::SAND.id() };
            let mut repeat: i32 = 1;
            Functions::startbatch(repeat);
            self.batch_glass_making(player, item, other_item).await;
        })
    }
    pub fn batch_glass_making<'a>(&'a self, player: &'a Player, item: &'a Item, other_item: i32) -> Later<'a, ()> {
        Box::pin(async move {
            if !Functions::can_receive(player, &Item::new(ItemId::MOLTEN_GLASS.id())) {
                player.message(&s("Your client does not support the desired object"));
                return;
            }
            if self.check_fatigue(player) {
                return;
            }
            let inventory: Inventory = player.get_carried_items().get_inventory();
            let item1: Item = inventory.get(inventory.get_last_index_by_id_2(other_item, &Optional::of(&Some(false))));
            let item2: Item = inventory.get(inventory.get_last_index_by_id_2(item.get_catalog_id(), &Optional::of(&Some(false))));
            if item1.is_null() || item2.is_null() {
                return;
            }
            Functions::thinkbubble(&item2);
            player.player_server_message(MessageType::QUEST, &s("you heat the sand and soda ash in the furnace to make glass"));
            player.get_carried_items().remove(&item1);
            player.get_carried_items().remove(&item2);
            Functions::delay().await;
            inventory.add(&Item::new_int_int(ItemId::MOLTEN_GLASS.id(), 1));
            inventory.add(&Item::new_int_int(ItemId::BUCKET.id(), 1));
            player.inc_exp(Skill::CRAFTING().get().id().unwrap(), 80, true);
            Functions::updatebatch();
            if !Functions::ifinterrupted() && !Functions::isbatchcomplete() {
                Functions::delay().await;
                self.batch_glass_making(player, item, other_item).await;
            }
        })
    }
    pub fn do_glass_blowing<'a>(&'a self, player: &'a Player, pipe: &'a Item, glass: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if glass.get_catalog_id() != ItemId::MOLTEN_GLASS.id() {
                return;
            }
            player.message(&s("what would you like to make?"));
            let options: Array<Str> = arr!([s("Vial"), s("orb"), s("Beer glass")]);
            let type_: i32 = Functions::multi(player, &options).await;
            if type_ < 0 || type_ > 2 {
                return;
            }
            let mut result: Item = null();
            let mut req_lvl: i32 = 0;
            let mut exp: i32 = 0;
            let mut result_gen: Str = null();
            match type_ {
                0 => {
                    result = Item::new_int_int(ItemId::EMPTY_VIAL.id(), 1);
                    req_lvl = 33;
                    exp = 140;
                    result_gen = s("vials");
                }
                1 => {
                    result = Item::new_int_int(ItemId::UNPOWERED_ORB.id(), 1);
                    req_lvl = 46;
                    exp = 210;
                    result_gen = s("orbs");
                }
                2 => {
                    result = Item::new_int_int(ItemId::BEER_GLASS.id(), 1);
                    req_lvl = 1;
                    exp = 70;
                    result_gen = s("beer glasses");
                }
                _ => {
                    return;
                }
            }
            let mut repeat: i32 = 1;
            Functions::startbatch(repeat);
            self.batch_glass_blowing(player, glass, &result, req_lvl, exp, &result_gen).await;
        })
    }
    pub fn batch_glass_blowing<'a>(&'a self, player: &'a Player, glass: &'a Item, result: &'a Item, req_lvl: i32, exp: i32, result_gen: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            let mut glass = glass.clone();
            if !Functions::can_receive(player, result) {
                player.message(&s("Your client does not support the desired object"));
                return;
            }
            let inventory: Inventory = player.get_carried_items().get_inventory();
            let config: ServerConfiguration = Functions::config();
            if player.get_skills().get_level(Skill::CRAFTING().get().id().unwrap()) < req_lvl {
                player.message(&cat!("You need a crafting level of ", req_lvl, " to make ", result_gen));
                return;
            }
            if self.check_fatigue(player) {
                return;
            }
            glass = player.get_carried_items().get_inventory().get(player.get_carried_items().get_inventory().get_last_index_by_id_2(glass.get_catalog_id(), &Optional::of(&Some(false))));
            if glass.is_null() {
                return;
            }
            player.get_carried_items().remove(&glass);
            Functions::delay().await;
            let mut message: Str = cat!("You make a ", result.get_def(&player.get_world()).get_name());
            let mut amount: i32 = 1;
            if result.get_catalog_id() == ItemId::EMPTY_VIAL.id() {
            }
            player.player_server_message(MessageType::QUEST, &message);
            if result.get_noted() {
                result.get_item_status().set_amount(amount);
                inventory.add(result);
            } else {
                {
                    let mut i: i32 = 0;
                    while i < amount {
                        inventory.add(result);
                        i += 1;
                    }
                }
            }
            player.inc_exp(Skill::CRAFTING().get().id().unwrap(), exp, true);
            Functions::updatebatch();
            if !Functions::ifinterrupted() && !Functions::isbatchcomplete() {
                Functions::delay_1(2).await;
                self.batch_glass_blowing(player, &glass, result, req_lvl, exp, result_gen).await;
            }
        })
    }
    pub fn do_cut_gem<'a>(&'a self, player: &'a Player, chisel: &'a Item, gem: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            let gem_def: ItemGemDef = player.get_world().get_server().get_entity_handler().get_item_gem_def(gem.get_catalog_id());
            if gem_def.is_null() {
                if gem.get_catalog_id() == ItemId::KING_BLACK_DRAGON_SCALE.id() {
                    if Functions::get_current_level(player, Skill::CRAFTING().get().id().unwrap()) < 90 {
                        player.message(&s("You need 90 crafting to split the scales"));
                        return;
                    }
                    if player.get_carried_items().remove(&Item::new_int_int(ItemId::KING_BLACK_DRAGON_SCALE.id(), 1)) > -1 {
                        player.message(&s("You chip the massive scale into 5 pieces"));
                        Functions::give(player, ItemId::CHIPPED_DRAGON_SCALE.id(), 5);
                        player.inc_exp(Skill::CRAFTING().get().id().unwrap(), 640 * 2, true);
                    }
                } else {
                    player.message(&s("Nothing interesting happens"));
                }
                return;
            }
            let mut repeat: i32 = 1;
            Functions::startbatch(repeat);
            self.batch_gem_cutting(player, gem, &gem_def).await;
        })
    }
    pub fn batch_gem_cutting<'a>(&'a self, player: &'a Player, gem: &'a Item, gem_def: &'a ItemGemDef) -> Later<'a, ()> {
        Box::pin(async move {
            if !Functions::can_receive(player, &Item::new(gem_def.get_gem_id())) {
                player.message(&s("Your client does not support the desired object"));
                return;
            }
            if player.get_skills().get_level(Skill::CRAFTING().get().id().unwrap()) < gem_def.get_req_level() {
                let pluralize: bool = gem_def.get_gem_id() <= ItemId::UNCUT_DRAGONSTONE.id();
                player.player_server_message(MessageType::QUEST, &cat!("you need a crafting level of ", gem_def.get_req_level(), " to cut ", if gem.get_def(&player.get_world()).get_name().contains(&s("ruby")) { s("rubies") } else { cat!(gem.get_def(&player.get_world()).get_name().replace_first(&s("(?i)uncut "), &s("")), if pluralize { s("s") } else { s("") }) }));
                return;
            }
            if self.check_fatigue(player) {
                return;
            }
            let item: Item = player.get_carried_items().get_inventory().get(player.get_carried_items().get_inventory().get_last_index_by_id_2(gem.get_catalog_id(), &Optional::of(&Some(false))));
            if item.is_null() {
                return;
            }
            player.get_carried_items().remove(&item);
            Functions::delay().await;
            let cut_gem: Item = Item::new_int_int(gem_def.get_gem_id(), 1);
            if DataConversions::in_array(&self.f().gems_that_fail.get(), gem.get_catalog_id()) && Formulae::smash_gem(gem.get_catalog_id(), gem_def.get_req_level(), player.get_skills().get_level(Skill::CRAFTING().get().id().unwrap())) {
                player.message(&cat!("You miss hit the chisel and smash the ", cut_gem.get_def(&player.get_world()).get_name(), " to pieces!"));
                player.get_carried_items().get_inventory().add(&Item::new(ItemId::CRUSHED_GEMSTONE.id()));
                if gem.get_catalog_id() == ItemId::UNCUT_RED_TOPAZ.id() {
                    player.inc_exp(Skill::CRAFTING().get().id().unwrap(), 25, true);
                } else if gem.get_catalog_id() == ItemId::UNCUT_JADE.id() {
                    player.inc_exp(Skill::CRAFTING().get().id().unwrap(), 20, true);
                } else {
                    player.inc_exp(Skill::CRAFTING().get().id().unwrap(), 15, true);
                }
            } else {
                player.get_carried_items().get_inventory().add_2(&cut_gem, true);
                let mut gem_name: Str = cut_gem.get_def(&player.get_world()).get_name();
                if !DataConversions::in_array(&self.f().gems_that_fail.get(), gem.get_catalog_id()) {
                    gem_name.to_lower_case();
                } else {
                    if gem_name.equals(&s("red topaz")) {
                        gem_name = s("Red Topaz");
                    } else {
                        gem_name = StringUtils::capitalize(&gem_name);
                    }
                }
                player.message(&cat!("You cut the ", gem_name));
                player.play_sound(&s("chisel"));
                player.inc_exp(Skill::CRAFTING().get().id().unwrap(), gem_def.get_exp(), true);
            }
            Functions::updatebatch();
            if !Functions::ifinterrupted() && !Functions::isbatchcomplete() {
                Functions::delay_1(2).await;
                self.batch_gem_cutting(player, gem, gem_def).await;
            }
        })
    }
    pub fn make_leather<'a>(&'a self, player: &'a Player, needle: &'a Item, leather: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if leather.get_catalog_id() != ItemId::LEATHER.id() {
                player.message(&s("Nothing interesting happens"));
                return;
            }
            if player.get_carried_items().get_inventory().count_id_2(ItemId::THREAD.id(), &Optional::of(&Some(false))) < 1 {
                player.message(&s("You need some thread to make anything out of leather"));
                return;
            }
            let custom_leather: bool = false;
            let options: Array<Str> = if custom_leather { arr!([s("Armour"), s("Gloves"), s("Boots"), s("More..."), s("Cancel")]) } else { arr!([s("Armour"), s("Gloves"), s("Boots"), s("Cancel")]) };
            let type_: i32 = Functions::multi(player, &options).await;
            if type_ < 0 || type_ > (if custom_leather { 4 } else { 3 }) {
                return;
            }
            let mut result: Item = null();
            let mut req_lvl: i32 = 0;
            let mut exp: i32 = 0;
            match type_ {
                0 => {
                    result = Item::new_int_int(ItemId::LEATHER_ARMOUR.id(), 1);
                    req_lvl = 14;
                    exp = 100;
                }
                1 => {
                    result = Item::new_int_int(ItemId::LEATHER_GLOVES.id(), 1);
                    req_lvl = 1;
                    exp = 55;
                }
                2 => {
                    result = Item::new_int_int(ItemId::BOOTS.id(), 1);
                    req_lvl = 7;
                    exp = 65;
                }
                3 => {
                    if !custom_leather {
                        return;
                    }
                    let custom_menu: Array<Str> = arr!([s("Chaps"), s("Top"), s("Skirt"), s("Cancel")]);
                    let custom_type: i32 = Functions::multi(player, &custom_menu).await;
                    if custom_type < 0 || custom_type > 3 {
                        return;
                    }
                    match custom_type {
                        0 => {
                            result = Item::new_int_int(ItemId::LEATHER_CHAPS.id(), 1);
                            req_lvl = 10;
                            exp = 80;
                        }
                        1 => {
                            result = Item::new_int_int(ItemId::LEATHER_TOP.id(), 1);
                            req_lvl = 14;
                            exp = 100;
                        }
                        2 => {
                            result = Item::new_int_int(ItemId::LEATHER_SKIRT.id(), 1);
                            req_lvl = 10;
                            exp = 80;
                        }
                        _ => {
                            return;
                        }
                    }
                }
                _ => {
                    return;
                }
            }
            let mut repeat: i32 = 1;
            Functions::startbatch(repeat);
            self.batch_leather(player, leather, &result, req_lvl, exp).await;
        })
    }
    pub fn batch_leather<'a>(&'a self, player: &'a Player, leather: &'a Item, result: &'a Item, req_lvl: i32, exp: i32) -> Later<'a, ()> {
        Box::pin(async move {
            if !Functions::can_receive(player, result) {
                player.message(&s("Your client does not support the desired object"));
                return;
            }
            if player.get_skills().get_level(Skill::CRAFTING().get().id().unwrap()) < req_lvl {
                player.player_server_message(MessageType::QUEST, &cat!("You need to have a crafting of level ", req_lvl, " or higher to make ", result.get_def(&player.get_world()).get_name()));
                return;
            }
            if self.check_fatigue(player) {
                return;
            }
            let item: Item = player.get_carried_items().get_inventory().get(player.get_carried_items().get_inventory().get_last_index_by_id_2(leather.get_catalog_id(), &Optional::of(&Some(false))));
            if item.is_null() {
                return;
            }
            player.get_carried_items().remove(&item);
            Functions::delay().await;
            player.message(&cat!("You make some ", result.get_def(&player.get_world()).get_name()));
            player.get_carried_items().get_inventory().add(result);
            player.inc_exp(Skill::CRAFTING().get().id().unwrap(), exp, true);
            if !player.get_cache().has_key(&s("part_reel_thread")) {
                player.get_cache().set(&s("part_reel_thread"), 1);
            } else {
                let parts: i32 = player.get_cache().get_int(&s("part_reel_thread"));
                if parts >= 4 {
                    player.message(&s("You use up one of your reels of thread"));
                    player.get_cache().remove(&s("part_reel_thread"));
                    player.get_carried_items().remove(&Item::new(ItemId::THREAD.id()));
                    if player.get_carried_items().get_inventory().count_id_2(ItemId::THREAD.id(), &Optional::of(&Some(false))) <= 0 {
                        return;
                    }
                } else {
                    player.get_cache().put(&s("part_reel_thread"), &Object::from(parts + 1));
                }
            }
            Functions::updatebatch();
            if !Functions::ifinterrupted() && !Functions::isbatchcomplete() {
                Functions::delay().await;
                self.batch_leather(player, leather, result, req_lvl, exp).await;
            }
        })
    }
    pub fn use_wool<'a>(&'a self, player: &'a Player, wool_ball: &'a Item, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            let mut new_id: i32 = 0;
            match ItemId::get_by_id(Some(item.get_catalog_id())).checked() {
                ItemId::UNSTRUNG_HOLY_SYMBOL_OF_SARADOMIN => {
                    new_id = ItemId::UNBLESSED_HOLY_SYMBOL.id();
                }
                ItemId::UNSTRUNG_UNHOLY_SYMBOL_OF_ZAMORAK => {
                    new_id = ItemId::UNBLESSED_UNHOLY_SYMBOL_OF_ZAMORAK.id();
                }
                ItemId::UNSTRUNG_GOLD_AMULET => {
                    new_id = ItemId::GOLD_AMULET.id();
                }
                ItemId::UNSTRUNG_SAPPHIRE_AMULET => {
                    new_id = ItemId::SAPPHIRE_AMULET.id();
                }
                ItemId::UNSTRUNG_EMERALD_AMULET => {
                    new_id = ItemId::EMERALD_AMULET.id();
                }
                ItemId::UNSTRUNG_RUBY_AMULET => {
                    new_id = ItemId::RUBY_AMULET.id();
                }
                ItemId::UNSTRUNG_DIAMOND_AMULET => {
                    new_id = ItemId::DIAMOND_AMULET.id();
                }
                ItemId::UNSTRUNG_DRAGONSTONE_AMULET => {
                    new_id = ItemId::UNENCHANTED_DRAGONSTONE_AMULET.id();
                }
                _ => {
                    return;
                }
            }
            let wool_amount: i32 = player.get_carried_items().get_inventory().count_id_2(wool_ball.get_catalog_id(), &Optional::of(&Some(false)));
            let amulet_amount: i32 = player.get_carried_items().get_inventory().count_id_2(item.get_catalog_id(), &Optional::of(&Some(false)));
            let mut repeat: i32 = 1;
            Functions::startbatch(repeat);
            self.batch_string(player, item, wool_ball, new_id).await;
        })
    }
    pub fn batch_string<'a>(&'a self, player: &'a Player, item: &'a Item, wool_ball: &'a Item, new_id: i32) -> Later<'a, ()> {
        Box::pin(async move {
            let mut item = item.clone();
            let mut wool_ball = wool_ball.clone();
            item = player.get_carried_items().get_inventory().get(player.get_carried_items().get_inventory().get_last_index_by_id_2(item.get_catalog_id(), &Optional::of(&Some(false))));
            wool_ball = player.get_carried_items().get_inventory().get(player.get_carried_items().get_inventory().get_last_index_by_id_2(wool_ball.get_catalog_id(), &Optional::of(&Some(false))));
            if item.is_null() || wool_ball.is_null() {
                return;
            }
            player.get_carried_items().remove(&wool_ball);
            player.get_carried_items().remove(&item);
            player.message(&cat!("You put some string on your ", item.get_def(&player.get_world()).get_name().to_lower_case()));
            player.get_carried_items().get_inventory().add(&Item::new(new_id));
            Functions::delay().await;
            Functions::updatebatch();
            if !Functions::ifinterrupted() && !Functions::isbatchcomplete() {
                Functions::delay().await;
                self.batch_string(player, &item, &wool_ball, new_id).await;
            }
        })
    }
    pub fn use_water<'a>(&'a self, player: &'a Player, water: &'a Item, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            let mut repeat: i32 = 1;
            Functions::startbatch(repeat);
            self.batch_water_clay(player, water, item).await;
        })
    }
    pub fn batch_water_clay<'a>(&'a self, player: &'a Player, water: &'a Item, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            let mut water = water.clone();
            let mut item = item.clone();
            let jug_id: i32 = Formulae::get_empty_jug(water.get_catalog_id());
            if jug_id == -1 {
                return;
            }
            water = player.get_carried_items().get_inventory().get(player.get_carried_items().get_inventory().get_last_index_by_id_2(water.get_catalog_id(), &Optional::of(&Some(false))));
            item = player.get_carried_items().get_inventory().get(player.get_carried_items().get_inventory().get_last_index_by_id_2(item.get_catalog_id(), &Optional::of(&Some(false))));
            if water.is_null() || item.is_null() {
                return;
            }
            player.get_carried_items().remove(&water);
            player.get_carried_items().remove(&item);
            player.get_carried_items().get_inventory().add(&Item::new(jug_id));
            player.get_carried_items().get_inventory().add(&Item::new(ItemId::SOFT_CLAY.id()));
            player.message(&s("You mix the clay and water"));
            Functions::delay_1(2).await;
            player.message(&s("You now have some soft workable clay"));
            Functions::updatebatch();
            if !Functions::ifinterrupted() && !Functions::isbatchcomplete() {
                Functions::delay().await;
                self.batch_water_clay(player, &water, &item).await;
            }
        })
    }
    pub fn pottery_item_name(&self, raw_name: &Str) -> Str {
        let uncap_name: Str = raw_name.to_lower_case();
        if uncap_name.starts_with(&s("unfired ")) {
            return uncap_name.substring_from(8);
        }
        return uncap_name.clone();
    }
    pub fn check_fatigue(&self, player: &Player) -> bool {
        return false;
    }
    pub fn block_use_inv(&self, player: &Player, inv_index: Option<i32>, item1: &Item, item2: &Item) -> bool {
        let gem_def: ItemGemDef = player.get_world().get_server().get_entity_handler().get_item_gem_def(item1.get_catalog_id());
        let gem_def2: ItemGemDef = player.get_world().get_server().get_entity_handler().get_item_gem_def(item2.get_catalog_id());
        let item1_id: i32 = item1.get_catalog_id();
        let item2_id: i32 = item2.get_catalog_id();
        if item1_id == ItemId::CHISEL.id() && (!gem_def.is_null() || !gem_def2.is_null()) {
            return true;
        } else if item2_id == ItemId::CHISEL.id() && (!gem_def.is_null() || !gem_def2.is_null()) {
            return true;
        } else if item1_id == ItemId::CHISEL.id() && item2_id == ItemId::KING_BLACK_DRAGON_SCALE.id() {
            return true;
        } else if item2_id == ItemId::CHISEL.id() && item1_id == ItemId::KING_BLACK_DRAGON_SCALE.id() {
            return true;
        } else if item1_id == ItemId::GLASSBLOWING_PIPE.id() {
            return true;
        } else if item2_id == ItemId::GLASSBLOWING_PIPE.id() {
            return true;
        } else if item1_id == ItemId::NEEDLE.id() {
            return true;
        } else if item2_id == ItemId::NEEDLE.id() {
            return true;
        } else if item1_id == ItemId::BALL_OF_WOOL.id() {
            return true;
        } else if item2_id == ItemId::BALL_OF_WOOL.id() {
            return true;
        } else if (item1_id == ItemId::BUCKET_OF_WATER.id() || item1_id == ItemId::JUG_OF_WATER.id()) && item2_id == ItemId::CLAY.id() {
            return true;
        } else if (item2_id == ItemId::BUCKET_OF_WATER.id() || item2_id == ItemId::JUG_OF_WATER.id()) && item1_id == ItemId::CLAY.id() {
            return true;
        } else {
            return item1_id == ItemId::MOLTEN_GLASS.id() && item2_id == ItemId::LENS_MOULD.id() || item1_id == ItemId::LENS_MOULD.id() && item2_id == ItemId::MOLTEN_GLASS.id();
        }
        unreachable!()
    }
    pub fn block_use_loc(&self, player: &Player, obj: &GameObject, item: &Item) -> bool {
        return self.crafting_type_checks(obj, item, player);
    }
}
