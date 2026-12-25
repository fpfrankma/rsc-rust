// Translated from com.openrsc.server.plugins.authentic.skills.smithing.Smelting by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Smelting(SmeltingFields): Obj, "com.openrsc.server.plugins.authentic.skills.smithing.Smelting" [UseLocTrigger] {
    }
    methods {
        USE_LOC_TRIGGER_ON_USE_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Item) -> Later<'b, ()> = |this, player, obj, item| Smelting::of(this).on_use_loc(player, obj, item);
        USE_LOC_TRIGGER_BLOCK_USE_LOC: fn(&Obj, &Player, &GameObject, &Item) -> bool = |this, player, obj, item| Smelting::of(this).block_use_loc(player, obj, item);
    }
}

impl Smelting {
    #[allow(non_snake_case)]
    pub fn FURNACE() -> &'static Field<i32> {
        static_field!(i32 = SceneryId::FURNACE.id())
    }
    #[allow(non_snake_case)]
    pub fn LAVA_FURNACE() -> &'static Field<i32> {
        static_field!(i32 = SceneryId::LAVA_FORGE.id())
    }
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn on_use_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == Smelting::FURNACE().get() && !DataConversions::in_array(&arr!([ItemId::GOLD_BAR.id(), ItemId::SILVER_BAR.id(), ItemId::SAND.id(), ItemId::GOLD_BAR_FAMILYCREST.id()]), item.get_catalog_id()) {
                if item.get_catalog_id() == ItemId::STEEL_BAR.id() && player.get_world().can_yield(&Item::new(ItemId::MULTI_CANNON_BALL.id())) && player.get_config().f().member_world.get() {
                    if player.get_carried_items().has_catalog_id(ItemId::CANNON_AMMO_MOULD.id()) {
                        let mut repeat: i32 = 1;
                        Functions::startbatch(repeat);
                        self.handle_cannon_ball_smelting(player).await;
                    } else {
                        player.message(&s("you heat the steel bar"));
                    }
                } else {
                    self.handle_regular_smelting(item, player, obj).await;
                }
            } else if obj.get_id() == Smelting::LAVA_FURNACE().get() {
                let stage: i32 = if player.get_cache().has_key(&s("miniquest_dwarf_youth_rescue")) { player.get_cache().get_int(&s("miniquest_dwarf_youth_rescue")) } else { -1 };
                if stage != 2 {
                    player.message(&s("You don't have permission to use this"));
                    return;
                }
                let mut amount: i32 = 0;
                if item.get_catalog_id() == ItemId::DRAGON_SWORD.id() {
                    amount = 1;
                } else if item.get_catalog_id() == ItemId::DRAGON_AXE.id() {
                    amount = 2;
                } else {
                    player.message(&s("Nothing interesting happens"));
                    return;
                }
                if Functions::get_current_level(player, Skill::SMITHING().get().id().unwrap()) < 90 {
                    player.message(&s("90 smithing is required to use this forge"));
                    return;
                }
                if player.get_carried_items().remove(&Item::new(item.get_catalog_id())) > -1 {
                    player.message(&cat!("You smelt the ", item.get_def(&player.get_world()).get_name(), "..."));
                    Functions::delay_1(5).await;
                    player.message(&cat!("And retrieve ", amount, " dragon bar", if amount > 1 { s("s") } else { s("") }));
                    Functions::give(player, ItemId::DRAGON_BAR.id(), amount);
                }
            }
        })
    }
    pub fn handle_cannon_ball_smelting<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            if Functions::get_current_level(player, Skill::SMITHING().get().id().unwrap()) < 30 {
                player.message(&s("You need at least level 30 smithing to make cannon balls"));
                return;
            }
            if player.get_quest_stage(ServerConstantsQuests::DWARF_CANNON) != -1 {
                player.message(&s("You need to complete the dwarf cannon quest"));
                return;
            }
            if player.get_carried_items().get_inventory().count_id_2(ItemId::STEEL_BAR.id(), &Optional::of(&Some(false))) < 1 {
                player.message(&s("You have no steel bars left"));
                return;
            }
            Functions::thinkbubble(&Item::new_int_int(ItemId::MULTI_CANNON_BALL.id(), 1));
            let messagedelay: i32 = 2;
            Functions::mes(&arr!([s("you heat the steel bar into a liquid state")]));
            Functions::delay_1(messagedelay).await;
            Functions::mes(&arr!([s("and pour it into your cannon ball mould")]));
            Functions::delay_1(messagedelay).await;
            Functions::mes(&arr!([s("you then leave it to cool for a short while")]));
            Functions::delay_1(messagedelay).await;
            player.get_carried_items().remove(&Item::new(ItemId::STEEL_BAR.id()));
            if player.get_fatigue() >= 150000 {
                player.message(&s("you are too tired to lift the ammo"));
                player.get_world().register_item(&GroundItem::new_6(&player.get_world(), ItemId::MULTI_CANNON_BALL.id(), player.get_x(), player.get_y(), 1, player));
                return;
            }
            player.inc_exp(Skill::SMITHING().get().id().unwrap(), 100, true);
            player.get_carried_items().get_inventory().add(&Item::new(ItemId::MULTI_CANNON_BALL.id()));
            if player.get_carried_items().get_equipment().has_equipped(ItemId::DWARVEN_RING.id()) {
                player.get_carried_items().get_inventory().add(&Item::new_int_int(ItemId::MULTI_CANNON_BALL.id(), 3));
                let mut charges: i32 = 0;
                if player.get_cache().has_key(&s("dwarvenring")) {
                    charges = player.get_cache().get_int(&s("dwarvenring")) + 1;
                    if charges >= 29 {
                        player.get_cache().remove(&s("dwarvenring"));
                        player.get_carried_items().shatter(&Item::new(ItemId::DWARVEN_RING.id()));
                    } else {
                        player.get_cache().put(&s("dwarvenring"), &charges.obj());
                    }
                } else {
                    player.get_cache().put(&s("dwarvenring"), &Object::from(1_i32));
                }
            }
            player.message(&s("it's very heavy"));
            Functions::updatebatch();
            if !Functions::ifinterrupted() && !Functions::isbatchcomplete() {
                player.message(&s("you repeat the process"));
                Functions::delay().await;
                self.handle_cannon_ball_smelting(player).await;
            }
        })
    }
    pub fn handle_regular_smelting<'a>(&'a self, item: &'a Item, player: &'a Player, obj: &'a GameObject) -> Later<'a, ()> {
        Box::pin(async move {
            if !Functions::in_array_object_objects(&item.get_catalog_id().obj(), &arr!([SmeltingSmelt::ADAMANTITE_ORE.get_id().obj(), SmeltingSmelt::COAL.get_id().obj(), SmeltingSmelt::COPPER_ORE.get_id().obj(), SmeltingSmelt::IRON_ORE.get_id().obj(), SmeltingSmelt::GOLD.get_id().obj(), SmeltingSmelt::MITHRIL_ORE.get_id().obj(), SmeltingSmelt::RUNITE_ORE.get_id().obj(), SmeltingSmelt::SILVER.get_id().obj(), SmeltingSmelt::TIN_ORE.get_id().obj(), ItemId::GOLD_FAMILYCREST.id().obj()])) {
                player.message(&s("Nothing interesting happens"));
                return;
            }
            let formatted_name: Str = item.get_def(&player.get_world()).get_name().to_upper_case().replace_all(&s(" "), &s("_"));
            let mut smelt: SmeltingSmelt = null();
            let ci: CarriedItems = player.get_carried_items();
            if item.get_catalog_id() == SmeltingSmelt::IRON_ORE.get_id() && Functions::get_current_level(player, Skill::SMITHING().get().id().unwrap()) >= 30 && ci.get_inventory().count_id_2(SmeltingSmelt::COAL.get_id(), &Optional::of(&Some(false))) >= 2 {
                let coal_change: Str = player.get_world().get_server().get_entity_handler().get_item_def(SmeltingSmelt::COAL.get_id()).get_name().to_upper_case();
                smelt = SmeltingSmelt::value_of(&coal_change);
            } else {
                smelt = SmeltingSmelt::value_of(&formatted_name);
            }
            if !ci.get_inventory().contains(item) {
                return;
            }
            if obj.get_location().obj().equals(&Point::location(399, 840).obj()) {
                if player.get_location().get_y() == 841 && !player.within_range_gameobject_int(obj, 2) && !player.within_range90_deg(obj, 2) {
                    return;
                }
            } else {
                if !player.within_range_gameobject_int(obj, 1) && !player.within_range90_deg(obj, 2) {
                    return;
                }
            }
            Functions::thinkbubble(item);
            if Functions::get_current_level(player, Skill::SMITHING().get().id().unwrap()) < smelt.get_required_level() {
                let smelt_or_work: Str = if smelt.get_smelt_bar_id() == ItemId::SILVER_BAR.id() || smelt.get_smelt_bar_id() == ItemId::GOLD_BAR.id() || smelt.get_smelt_bar_id() == ItemId::GOLD_BAR_FAMILYCREST.id() { s("work ") } else { s("smelt ") };
                let bar_def: ItemDefinition = player.get_world().get_server().get_entity_handler().get_item_def(smelt.get_smelt_bar_id());
                player.player_server_message(MessageType::QUEST, &Str::format(&s("You need to be at least level-%d smithing to %s %s"), &arr!([smelt.get_required_level().obj(), smelt_or_work.obj(), bar_def.get_name().to_lower_case().replace_all(&s("bar"), &s("")).obj()])));
                if smelt.get_smelt_bar_id() == ItemId::IRON_BAR.id() {
                    player.player_server_message(MessageType::QUEST, &s("Practice your smithing using tin and copper to make bronze"));
                }
                return;
            }
            if ci.get_inventory().count_id_2(smelt.get_req_ore_id(), &Optional::of(&Some(false))) < smelt.get_req_ore_amount() || ci.get_inventory().count_id_2(smelt.get_id(), &Optional::of(&Some(false))) < smelt.get_ore_amount() && smelt.get_req_ore_amount() != -1 {
                if smelt.get_id() == SmeltingSmelt::TIN_ORE.get_id() || item.get_catalog_id() == SmeltingSmelt::COPPER_ORE.get_id() {
                    player.player_server_message(MessageType::QUEST, &cat!("You also need some ", if item.get_catalog_id() == SmeltingSmelt::TIN_ORE.get_id() { s("copper") } else { s("tin") }, " to make bronze"));
                } else if smelt.get_id() == SmeltingSmelt::COAL.get_id() && (ci.get_inventory().count_id_2(SmeltingSmelt::IRON_ORE.get_id(), &Optional::of(&Some(false))) < 1 || ci.get_inventory().count_id_2(SmeltingSmelt::COAL.get_id(), &Optional::of(&Some(false))) <= 1) {
                    player.player_server_message(MessageType::QUEST, &s("You need 1 iron-ore and 2 coal to make steel"));
                } else {
                    player.player_server_message(MessageType::QUEST, &Str::format(&s("You need %d heaps of %s to smelt %s"), &arr!([smelt.get_req_ore_amount().obj(), player.get_world().get_server().get_entity_handler().get_item_def(smelt.get_req_ore_id()).get_name().to_lower_case().obj(), item.get_def(&player.get_world()).get_name().to_lower_case().replace_all(&s("ore"), &s("")).obj()])));
                }
                return;
            }
            let mut repeat: i32 = 1;
            Functions::startbatch(repeat);
            self.batch_smelt(player, item, smelt).await;
        })
    }
    pub fn batch_smelt<'a>(&'a self, player: &'a Player, item: &'a Item, smelt: SmeltingSmelt) -> Later<'a, ()> {
        Box::pin(async move {
            let mut item = item.clone();
            let mut smelt = smelt;
            let ci: CarriedItems = player.get_carried_items();
            item = ci.get_inventory().get(ci.get_inventory().get_last_index_by_id_2(item.get_catalog_id(), &Optional::of(&Some(false))));
            if item.is_null() {
                return;
            }
            let bar_name: Str = player.get_world().get_server().get_entity_handler().get_item_def(smelt.get_smelt_bar_id()).get_name().to_lower_case().replace_all(&s("bar"), &s(""));
            player.player_server_message(MessageType::QUEST, &self.smelt_string(&player.get_world(), smelt, &item));
            Functions::delay_1(3).await;
            if Functions::get_current_level(player, Skill::SMITHING().get().id().unwrap()) < smelt.get_required_level() {
                let smelt_or_work: Str = if smelt.get_smelt_bar_id() == ItemId::SILVER_BAR.id() || smelt.get_smelt_bar_id() == ItemId::GOLD_BAR.id() || smelt.get_smelt_bar_id() == ItemId::GOLD_BAR_FAMILYCREST.id() { s("work ") } else { s("smelt ") };
                player.player_server_message(MessageType::QUEST, &Str::format(&s("You need to be at least level-%d smithing to %s %s"), &arr!([smelt.get_required_level().obj(), smelt_or_work.obj(), bar_name.obj()])));
                if smelt.get_smelt_bar_id() == ItemId::IRON_BAR.id() {
                    player.player_server_message(MessageType::QUEST, &s("Practice your smithing using tin and copper to make bronze"));
                }
                return;
            }
            if ci.get_inventory().count_id_2(smelt.get_req_ore_id(), &Optional::of(&Some(false))) < smelt.get_req_ore_amount() || ci.get_inventory().count_id_2(smelt.get_id(), &Optional::of(&Some(false))) < smelt.get_ore_amount() && smelt.get_req_ore_amount() != -1 {
                if smelt.get_id() == SmeltingSmelt::COAL.get_id() && (ci.get_inventory().count_id_2(SmeltingSmelt::IRON_ORE.get_id(), &Optional::of(&Some(false))) < 1 || ci.get_inventory().count_id_2(SmeltingSmelt::COAL.get_id(), &Optional::of(&Some(false))) <= 1) {
                    player.player_server_message(MessageType::QUEST, &s("You need 1 iron-ore and 2 coal to make steel"));
                    return;
                }
                if smelt.get_id() == SmeltingSmelt::TIN_ORE.get_id() || item.get_catalog_id() == SmeltingSmelt::COPPER_ORE.get_id() {
                    player.player_server_message(MessageType::QUEST, &cat!("You also need some ", if item.get_catalog_id() == SmeltingSmelt::TIN_ORE.get_id() { s("copper") } else { s("tin") }, " to make bronze"));
                    return;
                } else {
                    player.player_server_message(MessageType::QUEST, &Str::format(&s("You need %d heaps of %s to smelt %s"), &arr!([smelt.get_req_ore_amount().obj(), player.get_world().get_server().get_entity_handler().get_item_def(smelt.get_req_ore_id()).get_name().to_lower_case().obj(), item.get_def(&player.get_world()).get_name().to_lower_case().replace_all(&s("ore"), &s("")).obj()])));
                    return;
                }
            }
            Functions::thinkbubble(&item);
            if ci.get_inventory().count_id_2(item.get_catalog_id(), &Optional::of(&Some(false))) > 0 {
                let mut skillcape: bool = false;
                if (smelt.get_id() == ItemId::COAL.id() || smelt.get_req_ore_id() == ItemId::COAL.id()) && SkillCapes::should_activate(player, ItemId::SMITHING_CAPE) {
                    skillcape = true;
                    player.message(&s("You heat the furnace using half the usual amount of coal"));
                }
                if item.get_catalog_id() == ItemId::GOLD_FAMILYCREST.id() {
                    ci.remove(&Item::new(ItemId::GOLD_FAMILYCREST.id()));
                } else {
                    let mut to_use: i32 = smelt.get_ore_amount();
                    if skillcape && smelt.get_id() == ItemId::COAL.id() {
                        to_use = smelt.get_ore_amount() / 2;
                    }
                    {
                        let mut i: i32 = 0;
                        while i < to_use {
                            ci.remove(&Item::new_int_int(smelt.get_id(), 1));
                            i += 1;
                        }
                    }
                }
                if smelt.get_req_ore_amount() > 0 {
                    let mut to_use: i32 = smelt.get_req_ore_amount();
                    if skillcape && smelt.get_req_ore_id() == ItemId::COAL.id() {
                        to_use = smelt.get_req_ore_amount() / 2;
                    }
                    {
                        let mut i: i32 = 0;
                        while i < to_use {
                            ci.remove(&Item::new_int_int(smelt.get_req_ore_id(), 1));
                            i += 1;
                        }
                    }
                }
                if smelt.get_id() == SmeltingSmelt::IRON_ORE.get_id() && DataConversions::random(0, 1) == 1 {
                    if ci.get_equipment().has_equipped(ItemId::RING_OF_FORGING.id()) {
                        player.message(&s("@or1@Your ring of forging shines brightly"));
                        Functions::give(player, smelt.get_smelt_bar_id(), 1);
                        if player.get_cache().has_key(&s("ringofforging")) {
                            let ring_check: i32 = player.get_cache().get_int(&s("ringofforging"));
                            if ring_check + 1 == 75 {
                                player.get_cache().remove(&s("ringofforging"));
                                ci.shatter(&Item::new(ItemId::RING_OF_FORGING.id()));
                            } else {
                                player.get_cache().set(&s("ringofforging"), ring_check + 1);
                            }
                        } else {
                            player.get_cache().put(&s("ringofforging"), &Object::from(1_i32));
                            player.message(&s("@or1@You start a new ring of forging"));
                        }
                    } else {
                        player.message(&s("The ore is too impure and you fail to refine it"));
                    }
                } else {
                    if item.get_catalog_id() == ItemId::GOLD_FAMILYCREST.id() {
                        Functions::give(player, ItemId::GOLD_BAR_FAMILYCREST.id(), 1);
                    } else {
                        Functions::give(player, smelt.get_smelt_bar_id(), 1);
                    }
                    player.player_server_message(MessageType::QUEST, &cat!("You retrieve a bar of ", bar_name));
                    let gauntlet_bonus: bool = ci.get_equipment().has_equipped(ItemId::GAUNTLETS_OF_GOLDSMITHING.id()) && player.get_cache().get_int(&s("famcrest_gauntlets")) == Gauntlets::GOLDSMITHING.id();
                    if gauntlet_bonus && Item::new(smelt.get_smelt_bar_id()).get_catalog_id() == ItemId::GOLD_BAR.id() {
                        player.inc_exp(Skill::SMITHING().get().id().unwrap(), smelt.get_xp() + 45, true);
                    } else {
                        player.inc_exp(Skill::SMITHING().get().id().unwrap(), smelt.get_xp(), true);
                    }
                }
                Functions::updatebatch();
                if !Functions::ifinterrupted() && !Functions::isbatchcomplete() {
                    if item.get_catalog_id() == SmeltingSmelt::IRON_ORE.get_id() && Functions::get_current_level(player, Skill::SMITHING().get().id().unwrap()) >= 30 && ci.get_inventory().count_id_2(SmeltingSmelt::COAL.get_id(), &Optional::of(&Some(false))) >= 2 {
                        let coal_change: Str = player.get_world().get_server().get_entity_handler().get_item_def(SmeltingSmelt::COAL.get_id()).get_name().to_upper_case();
                        smelt = SmeltingSmelt::value_of(&coal_change);
                    } else {
                        let formatted_name: Str = item.get_def(&player.get_world()).get_name().to_upper_case().replace_all(&s(" "), &s("_"));
                        smelt = SmeltingSmelt::value_of(&formatted_name);
                    }
                    self.batch_smelt(player, &item, smelt).await;
                }
            }
        })
    }
    pub fn smelt_string(&self, world: &World, smelt: SmeltingSmelt, item: &Item) -> Str {
        let mut message: Str = null();
        if smelt.get_smelt_bar_id() == ItemId::BRONZE_BAR.id() {
            message = s("You smelt the copper and tin together in the furnace");
        } else if smelt.get_smelt_bar_id() == ItemId::MITHRIL_BAR.id() || smelt.get_smelt_bar_id() == ItemId::ADAMANTITE_BAR.id() || smelt.get_smelt_bar_id() == ItemId::RUNITE_BAR.id() {
            message = cat!("You place the ", item.get_def(world).get_name().to_lower_case().replace_all(&s(" ore"), &s("")), " and ", smelt.get_req_ore_amount(), " heaps of ", world.get_server().get_entity_handler().get_item_def(smelt.get_req_ore_id()).get_name().to_lower_case(), " into the furnace");
        } else if smelt.get_smelt_bar_id() == ItemId::STEEL_BAR.id() {
            message = s("You place the iron and 2 heaps of coal into the furnace");
        } else if smelt.get_smelt_bar_id() == ItemId::IRON_BAR.id() {
            message = cat!("You smelt the ", item.get_def(world).get_name().to_lower_case().replace_all(&s(" ore"), &s("")), " in the furnace");
        } else if smelt.get_smelt_bar_id() == ItemId::SILVER_BAR.id() || smelt.get_smelt_bar_id() == ItemId::GOLD_BAR.id() || smelt.get_smelt_bar_id() == ItemId::GOLD_BAR_FAMILYCREST.id() {
            message = cat!("You place a lump of ", item.get_def(world).get_name().to_lower_case().replace_all(&s(" ore"), &s("")), " in the furnace");
        }
        return message.clone();
    }
    pub fn block_use_loc(&self, player: &Player, obj: &GameObject, item: &Item) -> bool {
        return obj.get_id() == Smelting::FURNACE().get() && !DataConversions::in_array(&arr!([ItemId::GOLD_BAR.id(), ItemId::SILVER_BAR.id(), ItemId::SODA_ASH.id(), ItemId::SAND.id(), ItemId::GOLD_BAR_FAMILYCREST.id(), ItemId::TREATED_HIDE.id()]), item.get_catalog_id()) || obj.get_id() == Smelting::LAVA_FURNACE().get() && item.get_catalog_id() != ItemId::TREATED_HIDE.id();
    }
}

java_enum! {
    pub SmeltingSmelt(SmeltingSmeltFields) "com.openrsc.server.plugins.authentic.skills.smithing.Smelting$Smelt" [] {
        id: i32,
        xp: i32,
        required_level: i32,
        ore_amount: i32,
        smelt_bar_id: i32,
        requested_ore_id: i32,
        requested_ore_amount: i32,
    }
    constants {
        COPPER_ORE = 0 => |it| it.init(ItemId::COPPER_ORE.id(), 25, 1, 1, 169, 202, 1);
        TIN_ORE = 1 => |it| it.init(ItemId::TIN_ORE.id(), 25, 1, 1, 169, 150, 1);
        IRON_ORE = 2 => |it| it.init(ItemId::IRON_ORE.id(), 50, 15, 1, 170, -1, -1);
        SILVER = 3 => |it| it.init(ItemId::SILVER.id(), 54, 20, 1, 384, -1, -1);
        GOLD = 4 => |it| it.init(ItemId::GOLD.id(), 90, 40, 1, 172, -1, -1);
        MITHRIL_ORE = 5 => |it| it.init(ItemId::MITHRIL_ORE.id(), 120, 50, 1, 173, 155, 4);
        ADAMANTITE_ORE = 6 => |it| it.init(ItemId::ADAMANTITE_ORE.id(), 150, 70, 1, 174, 155, 6);
        COAL = 7 => |it| it.init(ItemId::COAL.id(), 70, 30, 2, 171, 151, 1);
        RUNITE_ORE = 8 => |it| it.init(ItemId::RUNITE_ORE.id(), 200, 85, 1, 408, 155, 8);
    }
}

impl SmeltingSmelt {
    pub fn init(&self, item_id: i32, exp: i32, req: i32, ore_amount: i32, bar_id: i32, req_ore_id: i32, req_ore_amount: i32) {
        self.f().id.set(item_id);
        self.f().xp.set(exp);
        self.f().required_level.set(req);
        self.f().ore_amount.set(ore_amount);
        self.f().smelt_bar_id.set(bar_id);
        self.f().requested_ore_id.set(req_ore_id);
        self.f().requested_ore_amount.set(req_ore_amount);
    }
    pub fn get_id(&self) -> i32 {
        return self.f().id.get();
    }
    pub fn get_xp(&self) -> i32 {
        return self.f().xp.get();
    }
    pub fn get_required_level(&self) -> i32 {
        return self.f().required_level.get();
    }
    pub fn get_ore_amount(&self) -> i32 {
        return self.f().ore_amount.get();
    }
    pub fn get_smelt_bar_id(&self) -> i32 {
        return self.f().smelt_bar_id.get();
    }
    pub fn get_req_ore_id(&self) -> i32 {
        return self.f().requested_ore_id.get();
    }
    pub fn get_req_ore_amount(&self) -> i32 {
        return self.f().requested_ore_amount.get();
    }
}
