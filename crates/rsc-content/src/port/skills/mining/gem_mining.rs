// Translated from com.openrsc.server.plugins.authentic.skills.mining.GemMining by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub GemMining(GemMiningFields): Obj, "com.openrsc.server.plugins.authentic.skills.mining.GemMining" [OpLocTrigger, UseLocTrigger] {
    }
    methods {
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| GemMining::of(this).block_op_loc(player, obj, command);
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, command| GemMining::of(this).on_op_loc(player, obj, command);
        USE_LOC_TRIGGER_ON_USE_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Item) -> Later<'b, ()> = |this, player, object, item| GemMining::of(this).on_use_loc(player, object, item);
        USE_LOC_TRIGGER_BLOCK_USE_LOC: fn(&Obj, &Player, &GameObject, &Item) -> bool = |this, player, obj, item| GemMining::of(this).block_use_loc(player, obj, item);
    }
}

impl GemMining {
    pub const GEM_ROCK: i32 = 588;
    #[allow(non_snake_case)]
    pub fn gemWeightsWithoutDragonstone() -> &'static Field<Array<i32>> {
        static_field!(Array<i32> = arr!([64, 32, 16, 8, 3, 3, 2]))
    }
    #[allow(non_snake_case)]
    pub fn gemWeightsWithDragonstone() -> &'static Field<Array<i32>> {
        static_field!(Array<i32> = arr!([60, 30, 15, 9, 5, 5, 4]))
    }
    #[allow(non_snake_case)]
    pub fn gemIds() -> &'static Field<Array<i32>> {
        static_field!(Array<i32> = arr!([ItemId::UNCUT_OPAL.id(), ItemId::UNCUT_JADE.id(), ItemId::UNCUT_RED_TOPAZ.id(), ItemId::UNCUT_SAPPHIRE.id(), ItemId::UNCUT_EMERALD.id(), ItemId::UNCUT_RUBY.id(), ItemId::UNCUT_DIAMOND.id()]))
    }
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn handle_gem_rock_mining<'a>(&'a self, obj: &'a GameObject, player: &'a Player, click: i32) -> Later<'a, ()> {
        Box::pin(async move {
            let def: ObjectMiningDef = player.get_world().get_server().get_entity_handler().get_object_mining_def(obj.get_id());
            let axe_id: i32 = Mining::get_axe(player);
            let mine_lvl: i32 = player.get_skills().get_level(Skill::MINING().get().id().unwrap());
            let mut repeat: i32 = 1;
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
            if !player.within_range_gameobject_int(obj, 1) {
                return;
            }
            if player.f().click.get() == 1 {
                player.play_sound(&s("prospect"));
                player.player_server_message(MessageType::QUEST, &s("You examine the rock for ores..."));
                Functions::delay_1(3).await;
                if obj.get_id() != GemMining::GEM_ROCK {
                    player.player_server_message(MessageType::QUEST, &s("You fail to find anything interesting"));
                } else {
                    player.player_server_message(MessageType::QUEST, &s("This rock contains gems"));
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
            if player.f().click.get() == 0 && obj.get_id() != GemMining::GEM_ROCK {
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
            Functions::startbatch(repeat);
            self.batch_mining(player, obj, axe_id, mine_lvl).await;
        })
    }
    pub fn batch_mining<'a>(&'a self, player: &'a Player, obj: &'a GameObject, axe_id: i32, mine_lvl: i32) -> Later<'a, ()> {
        Box::pin(async move {
            player.play_sound(&s("mine"));
            let pick_bubble_id: i32 = if player.get_client_limitations().f().supports_typed_pickaxes.get() { ItemId::IRON_PICKAXE.id() } else { ItemId::BRONZE_PICKAXE.id() };
            Functions::thinkbubble(&Item::new(pick_bubble_id));
            player.player_server_message(MessageType::QUEST, &s("You have a swing at the rock!"));
            Functions::delay_1(3).await;
            if player.get_fatigue() >= 150000 {
                Functions::thinkbubble(&Item::new(axe_id));
                player.player_server_message(MessageType::QUEST, &s("You are too tired to mine this rock"));
                return;
            }
            if self.get_gem(player, 40, player.get_skills().get_level(Skill::MINING().get().id().unwrap()), axe_id) && mine_lvl >= 40 {
                let gem: Item = Item::new_int_int(self.get_gem_formula(player.get_carried_items().get_equipment().has_equipped(ItemId::CHARGED_DRAGONSTONE_AMULET.id())), 1);
                let object: GameObject = player.get_view_area().get_game_object_3(obj.get_id(), obj.get_x(), obj.get_y());
                player.message(&self.mined_string(gem.get_catalog_id()));
                player.inc_exp(Skill::MINING().get().id().unwrap(), 260, true);
                player.get_carried_items().get_inventory().add(&gem);
                if EnchantedCrowns::should_activate(player, ItemId::CROWN_OF_THE_ITEMS) {
                    player.player_server_message(MessageType::QUEST, &s("Your crown shines and an extra item appears on the ground"));
                    player.get_world().register_item_2(&GroundItem::new_6(&player.get_world(), gem.get_catalog_id(), player.get_x(), player.get_y(), 1, player), 640 * 50);
                    EnchantedCrowns::use_charge(player, ItemId::CROWN_OF_THE_ITEMS);
                }
                if !object.is_null() && object.get_id() == obj.get_id() {
                    Functions::changeloc_3(obj, 120 * 1000, SceneryId::ROCK_GENERIC.id());
                }
                return;
            } else {
                player.player_server_message(MessageType::QUEST, &s("You only succeed in scratching the rock"));
                if !Functions::isbatchcomplete() {
                    let check_obj: GameObject = player.get_view_area().get_game_object_3(obj.get_id(), obj.get_x(), obj.get_y());
                    if check_obj.is_null() {
                        return;
                    }
                }
            }
            let obj_rock: GameObject = player.get_view_area().get_game_object_3(obj.get_id(), obj.get_x(), obj.get_y());
            if obj_rock.is_null() {
                Functions::stopbatch();
                return;
            }
            Functions::updatebatch();
            let custom_batch: bool = false;
            if !Functions::isbatchcomplete() {
                if !custom_batch || !Functions::ifinterrupted() {
                    self.batch_mining(player, obj, axe_id, mine_lvl).await;
                }
            }
        })
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        return obj.get_id() == GemMining::GEM_ROCK && (command.equals(&s("mine")) || command.equals(&s("prospect")));
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == GemMining::GEM_ROCK && (command.equals(&s("mine")) || command.equals(&s("prospect"))) {
                self.handle_gem_rock_mining(obj, player, player.f().click.get()).await;
            }
        })
    }
    pub fn calc_axe_bonus(&self, axe_id: i32) -> i32 {
        return 0;
    }
    pub fn get_gem(&self, player: &Player, req: i32, mining_level: i32, axe_id: i32) -> bool {
        return Formulae::calc_gathering_successful_legacy_3(req, mining_level, self.calc_axe_bonus(axe_id));
    }
    pub fn get_gem_formula(&self, dragonstone_ammy: bool) -> i32 {
        return if dragonstone_ammy { Formulae::weighted_random_choice(&GemMining::gemIds().get(), &GemMining::gemWeightsWithDragonstone().get()) } else { Formulae::weighted_random_choice(&GemMining::gemIds().get(), &GemMining::gemWeightsWithoutDragonstone().get()) };
    }
    pub fn mined_string(&self, gem_id: i32) -> Str {
        if gem_id == ItemId::UNCUT_OPAL.id() {
            return s("You just mined an Opal!");
        } else if gem_id == ItemId::UNCUT_JADE.id() {
            return s("You just mined a piece of Jade!");
        } else if gem_id == ItemId::UNCUT_RED_TOPAZ.id() {
            return s("You just mined a Red Topaz!");
        } else if gem_id == ItemId::UNCUT_SAPPHIRE.id() {
            return s("You just found a sapphire!");
        } else if gem_id == ItemId::UNCUT_EMERALD.id() {
            return s("You just found an emerald!");
        } else if gem_id == ItemId::UNCUT_RUBY.id() {
            return s("You just found a ruby!");
        } else if gem_id == ItemId::UNCUT_DIAMOND.id() {
            return s("You just found a diamond!");
        }
        return null();
    }
    pub fn on_use_loc<'a>(&'a self, player: &'a Player, object: &'a GameObject, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if Functions::in_array(item.get_catalog_id(), &Formulae::miningAxeIDs().get()) && !player.get_client_limitations().f().supports_click_mine.get() && object.get_id() == GemMining::GEM_ROCK {
                player.f().click.set(0);
                self.handle_gem_rock_mining(object, player, 0).await;
            }
        })
    }
    pub fn block_use_loc(&self, player: &Player, obj: &GameObject, item: &Item) -> bool {
        return Functions::in_array(item.get_catalog_id(), &Formulae::miningAxeIDs().get()) && !player.get_client_limitations().f().supports_click_mine.get() && obj.get_id() == GemMining::GEM_ROCK;
    }
}
