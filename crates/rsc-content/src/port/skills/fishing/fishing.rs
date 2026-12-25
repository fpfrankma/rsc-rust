// Translated from com.openrsc.server.plugins.authentic.skills.fishing.Fishing by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Fishing(FishingFields): Obj, "com.openrsc.server.plugins.authentic.skills.fishing.Fishing" [OpLocTrigger, UseLocTrigger] {
    }
    methods {
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, object, command| Fishing::of(this).on_op_loc(player, object, command);
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| Fishing::of(this).block_op_loc(player, obj, command);
        USE_LOC_TRIGGER_ON_USE_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Item) -> Later<'b, ()> = |this, player, object, item| Fishing::of(this).on_use_loc(player, object, item);
        USE_LOC_TRIGGER_BLOCK_USE_LOC: fn(&Obj, &Player, &GameObject, &Item) -> bool = |this, player, obj, item| Fishing::of(this).block_use_loc(player, obj, item);
    }
}

impl Fishing {
    pub const TUTORIAL_FISH_ID: i32 = 493;
    pub const DEPLETED_FISH_ROCK_ID: i32 = 668;
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn get_fish(&self, object_fishing_def: &ObjectFishingDef, fishing_level: i32) -> ObjectFishDef {
        return object_fishing_def.fishing_attempt_result(fishing_level);
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, object: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if command.equals(&s("lure")) || command.equals(&s("bait")) || command.equals(&s("net")) || command.equals(&s("harpoon")) || command.equals(&s("cage")) {
                self.handle_fishing(object, player, player.f().click.get(), command).await;
            }
        })
    }
    pub fn handle_fishing<'a>(&'a self, object: &'a GameObject, player: &'a Player, click: i32, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            let entity_handler: EntityHandler = player.get_world().get_server().get_entity_handler();
            let def: ObjectFishingDef = entity_handler.get_object_fishing_def(object.get_id(), click);
            let inventory: Inventory = player.get_carried_items().get_inventory();
            if def.is_null() || !player.within_range_gameobject_int(object, 1) || self.is_fatigued(player) {
                return;
            }
            if object.get_id() == Fishing::TUTORIAL_FISH_ID && player.get_skills().get_experience(Skill::FISHING().get().id().unwrap()) >= 200 {
                Functions::mes(&arr!([s("that's enough fishing for now")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("go through the next door to continue the tutorial")]));
                Functions::delay_1(3).await;
                return;
            }
            if !self.is_fishing_level_ok(&entity_handler, object, player, command, &def) {
                return;
            }
            if !self.has_net(&def, &entity_handler, player, &inventory, command) {
                return;
            }
            if !self.has_bait(&def, player, &inventory) {
                return;
            }
            let mut repeat: i32 = 1;
            Functions::startbatch(repeat);
            self.batch_fishing(&entity_handler, player, &def, object).await;
        })
    }
    pub fn has_bait(&self, def: &ObjectFishingDef, player: &Player, inventory: &Inventory) -> bool {
        let bait_id: i32 = def.get_bait_id();
        if bait_id >= 0 {
            if inventory.count_id_2(bait_id, &Optional::of(&Some(false))) <= 0 {
                player.player_server_message(MessageType::QUEST, &self.out_of_bait(bait_id));
                return false;
            }
        }
        return true;
    }
    pub fn has_net(&self, def: &ObjectFishingDef, entity_handler: &EntityHandler, player: &Player, inventory: &Inventory, command: &Str) -> bool {
        let net_id: i32 = def.get_net_id();
        if inventory.count_id_2(net_id, &Optional::of(&Some(false))) <= 0 {
            player.player_server_message(MessageType::QUEST, &cat!("You need a ", entity_handler.get_item_def(net_id).get_name().to_lower_case(), " to ", if command.equals(&s("lure")) || command.equals(&s("bait")) { command.clone() } else { if def.get_bait_id() > 0 { s("bait") } else { s("catch") } }, " ", if !command.contains(&s("cage")) { s("these fish") } else { cat!(entity_handler.get_item_def(def.get_fish_defs().at(0).get_id()).get_name().to_lower_case().substring_from(4), "s") }));
            return false;
        }
        return true;
    }
    pub fn is_fishing_level_ok(&self, entity_handler: &EntityHandler, object: &GameObject, player: &Player, command: &Str, def: &ObjectFishingDef) -> bool {
        if player.get_skills().get_level(Skill::FISHING().get().id().unwrap()) < def.get_req_level(&player.get_world()) {
            player.player_server_message(MessageType::QUEST, &cat!("You need at least level ", def.get_req_level(&player.get_world()), " ", self.fishing_requirement_string(object, command), " ", if !command.contains(&s("cage")) { s("these fish") } else { cat!(entity_handler.get_item_def(def.get_fish_defs().at(0).get_id()).get_name().to_lower_case().substring_from(4), "s") }));
            return false;
        }
        return true;
    }
    pub fn test_big_net_fishing(&self, level: i32, trials: i32, player: &Player) {
        let big_net: ObjectFishingDef = player.get_world().get_server().get_entity_handler().get_object_fishing_def(261, 0);
        if big_net.is_null() {
            return;
        }
        let fish_lst: List<ObjectFishDef> = List::<ObjectFishDef>::new();
        for i in 0..trials {
            self.do_big_net_fishing_roll(&fish_lst, &big_net, level);
        }
        let results: Array<i32> = Array::<i32>::new(1290);
        for fish in fish_lst.each() {
            results.add(fish.get_id(), 1);
        }
        Functions::mes(&arr!([cat!("@whi@At level @gre@", level, "@whi@ in @gre@", trials, "@whi@ attempts:")]));
        for i in 0..1290 {
            if results.at(i) > 0 {
                Functions::mes(&arr!([cat!("@whi@We got @gre@", results.at(i), "@whi@ of id @mag@", i)]));
            }
        }
    }
    pub fn batch_fishing<'a>(&'a self, entity_handler: &'a EntityHandler, player: &'a Player, def: &'a ObjectFishingDef, object: &'a GameObject) -> Later<'a, ()> {
        Box::pin(async move {
            let inventory: Inventory = player.get_carried_items().get_inventory();
            let net_id: i32 = def.get_net_id();
            let bait_id: i32 = def.get_bait_id();
            player.player_server_message(MessageType::QUEST, &cat!("You attempt to catch ", self.try_to_catch_fish_string(def)));
            player.play_sound(&s("fish"));
            Functions::thinkbubble(&Item::new(def.get_net_id()));
            Functions::delay_1(4).await;
            if !self.has_bait(def, player, &inventory) {
                return;
            }
            if self.is_fatigued(player) {
                return;
            }
            let fish_lst: List<ObjectFishDef> = List::<ObjectFishDef>::new();
            let obj: GameObject = player.get_view_area().get_game_object_3(object.get_id(), object.get_x(), object.get_y());
            let mut a_fish_def: ObjectFishDef = null();
            if object.get_id() == Fishing::TUTORIAL_FISH_ID {
                a_fish_def = self.get_fish(def, player.get_skills().get_level(Skill::FISHING().get().id().unwrap()));
                if !a_fish_def.is_null() {
                    fish_lst.add(&a_fish_def);
                }
                if fish_lst.size() > 0 {
                    player.player_server_message(MessageType::QUEST, &s("You catch some shrimps"));
                    inventory.add(&Item::new(fish_lst.get(0).get_id()));
                    player.inc_exp(Skill::FISHING().get().id().unwrap(), fish_lst.get(0).get_exp(), true);
                    if player.get_cache().has_key(&s("tutorial")) && player.get_cache().get_int(&s("tutorial")) == 41 {
                        player.get_cache().set(&s("tutorial"), 42);
                    }
                } else {
                    if player.get_cache().has_key(&s("tutorial")) && player.get_cache().get_int(&s("tutorial")) == 41 {
                        player.message(&s("keep trying, you'll catch something soon"));
                    } else {
                        player.player_server_message(MessageType::QUEST, &s("You fail to catch anything"));
                    }
                }
            } else if net_id == ItemId::BIG_NET.id() {
                let big_net: ObjectFishingDef = entity_handler.get_object_fishing_def(261, 0);
                if big_net.is_null() {
                    return;
                }
                let fish_rolls: i32 = self.do_big_net_fishing_roll(&fish_lst, &big_net, player.get_skills().get_level(Skill::FISHING().get().id().unwrap()));
                for fish_def in fish_lst.each() {
                    let fish: Item = Item::new(fish_def.get_id());
                    match ItemId::get_by_id(Some(fish_def.get_id())).checked() {
                        ItemId::RAW_BASS => {
                            player.player_server_message(MessageType::QUEST, &s("You catch a bass"));
                        }
                        ItemId::RAW_COD => {
                            player.player_server_message(MessageType::QUEST, &s("You catch a cod"));
                        }
                        ItemId::RAW_MACKEREL => {
                            player.player_server_message(MessageType::QUEST, &s("You catch a mackerel"));
                        }
                        ItemId::OYSTER => {
                            player.player_server_message(MessageType::QUEST, &s("You catch an oyster shell"));
                        }
                        ItemId::CASKET => {
                            player.player_server_message(MessageType::QUEST, &s("You catch a casket"));
                        }
                        ItemId::BOOTS => {
                            player.player_server_message(MessageType::QUEST, &s("You catch some boots"));
                        }
                        ItemId::LEATHER_GLOVES => {
                            player.player_server_message(MessageType::QUEST, &s("You catch some gloves"));
                        }
                        ItemId::SEAWEED => {
                            player.player_server_message(MessageType::QUEST, &s("You catch some seaweed"));
                        }
                        _ => {
                            player.player_server_message(MessageType::QUEST, &s("You catch something really surprising: a bug! Please report this bug!"));
                        }
                    }
                    player.get_carried_items().get_inventory().add(&fish);
                    player.inc_exp(Skill::FISHING().get().id().unwrap(), fish_def.get_exp(), true);
                }
                if fish_lst.size() == 0 && fish_rolls == 9 {
                    player.player_server_message(MessageType::QUEST, &s("You fail to catch anything"));
                }
                if fish_lst.size() > 0 {
                    self.handle_depletable_fishing(player, def, object);
                }
            } else {
                a_fish_def = self.get_fish(def, player.get_skills().get_level(Skill::FISHING().get().id().unwrap()));
                if !a_fish_def.is_null() {
                    fish_lst.add(&a_fish_def);
                }
                if fish_lst.size() == 0 {
                    player.player_server_message(MessageType::QUEST, &s("You fail to catch anything"));
                    if !Functions::isbatchcomplete() {
                        let check_obj: GameObject = player.get_view_area().get_game_object_3(object.get_id(), object.get_x(), object.get_y());
                        if check_obj.is_null() {
                            return;
                        }
                    }
                } else {
                    let fish: Item = Item::new(fish_lst.get(0).get_id());
                    if bait_id >= 0 {
                        let idx: i32 = player.get_carried_items().get_inventory().get_last_index_by_id_2(bait_id, &Optional::of(&Some(false)));
                        let bait: Item = player.get_carried_items().get_inventory().get(idx);
                        if bait.is_null() {
                            if player.get_carried_items().get_inventory().count_id_2(bait_id, &Optional::of(&Some(false))) <= 0 {
                                player.player_server_message(MessageType::QUEST, &self.out_of_bait(bait_id));
                                return;
                            }
                        }
                        player.get_carried_items().remove(&Item::new_4(bait.get_catalog_id(), 1, false, bait.get_item_id()));
                    }
                    match ItemId::get_by_id(Some(fish.get_catalog_id())).checked() {
                        ItemId::RAW_SHARK => {
                            player.player_server_message(MessageType::QUEST, &s("You catch a shark!"));
                        }
                        ItemId::RAW_SHRIMP => {
                            player.player_server_message(MessageType::QUEST, &s("You catch some shrimps"));
                        }
                        ItemId::RAW_ANCHOVIES => {
                            player.player_server_message(MessageType::QUEST, &s("You catch some anchovies"));
                        }
                        _ => {
                            let fish_name: Str = fish.get_def(&player.get_world()).get_name().to_lower_case().replace(&s("raw "), &s(""));
                            player.player_server_message(MessageType::QUEST, &cat!("You catch a ", fish_name));
                        }
                    }
                    inventory.add(&fish);
                    player.inc_exp(Skill::FISHING().get().id().unwrap(), fish_lst.get(0).get_exp(), true);
                    if EnchantedCrowns::should_activate(player, ItemId::CROWN_OF_THE_ITEMS) {
                        player.player_server_message(MessageType::QUEST, &s("Your crown shines and an extra item appears on the ground"));
                        player.get_world().register_item_2(&GroundItem::new_6(&player.get_world(), fish.get_catalog_id(), player.get_x(), player.get_y(), 1, player), 640 * 50);
                        EnchantedCrowns::use_charge(player, ItemId::CROWN_OF_THE_ITEMS);
                    }
                    self.handle_depletable_fishing(player, def, object);
                }
            }
            let fishing_spot: GameObject = player.get_view_area().get_game_object_3(object.get_id(), object.get_x(), object.get_y());
            if fishing_spot.is_null() {
                Functions::stopbatch();
                return;
            }
            Functions::updatebatch();
            if !Functions::ifinterrupted() && !Functions::isbatchcomplete() {
                Functions::delay().await;
                self.batch_fishing(entity_handler, player, def, object).await;
            }
        })
    }
    pub fn handle_depletable_fishing(&self, player: &Player, def: &ObjectFishingDef, object: &GameObject) {
    }
    pub fn do_big_net_fishing_roll(&self, fish_lst: &List<ObjectFishDef>, big_net: &ObjectFishingDef, player_level: i32) -> i32 {
        let mut fish_rolls: i32 = 0;
        for fish in big_net.get_fish_defs().each() {
            if player_level >= fish.get_req_level() {
                let rolls: i32 = if fish.get_id() == ItemId::RAW_MACKEREL.id() { 2 } else { 1 };
                for roll in 0..rolls {
                    fish_rolls += 1;
                    if fish.f().rate.get().at(player_level) > Math::random() {
                        fish_lst.add(&fish);
                    }
                }
            }
        }
        return fish_rolls;
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        if obj.get_id() == 351 || obj.get_id() == 352 || obj.get_id() == 353 || obj.get_id() == 354 {
            return false;
        }
        if command.equals(&s("lure")) || command.equals(&s("bait")) || command.equals(&s("net")) || command.equals(&s("harpoon")) || command.equals(&s("cage")) {
            return true;
        }
        return false;
    }
    pub fn out_of_bait(&self, bait_id: i32) -> Str {
        if bait_id == ItemId::FISHING_BAIT.id() {
            return s("You don't have any fishing bait left");
        }
        if bait_id == ItemId::FEATHER.id() {
            return s("You don't have any feathers left to lure the fish");
        }
        return s("You are out of an unknown bait. Please report this.");
    }
    pub fn fishing_requirement_string(&self, obj: &GameObject, command: &Str) -> Str {
        let mut name: Str = s("");
        if command.equals(&s("bait")) {
            name = s("fishing to bait");
        } else if command.equals(&s("lure")) {
            name = s("fishing to lure");
        } else if command.equals(&s("net")) {
            name = s("fishing to net");
        } else if command.equals(&s("harpoon")) {
            name = s("fishing to harpoon");
        } else if command.equals(&s("cage")) {
            name = s("fishing to catch");
        }
        return name.clone();
    }
    pub fn try_to_catch_fish_string(&self, def: &ObjectFishingDef) -> Str {
        let mut name: Str = s("");
        if def.get_net_id() == ItemId::NET.id() {
            name = s("some fish");
        } else if def.get_net_id() == ItemId::LOBSTER_POT.id() {
            name = s("a lobster");
        } else {
            name = s("a fish");
        }
        return name.clone();
    }
    pub fn is_fatigued(&self, player: &Player) -> bool {
        if player.get_fatigue() >= 150000 {
            player.player_server_message(MessageType::QUEST, &s("You are too tired to catch this fish"));
            return true;
        }
        return false;
    }
    pub fn on_use_loc<'a>(&'a self, player: &'a Player, object: &'a GameObject, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            let def: GameObjectDef = player.get_world().get_server().get_entity_handler().get_game_object_def(object.get_id());
            if Functions::in_array(item.get_catalog_id(), &Formulae::fishingToolIDs().get()) && !player.get_client_limitations().f().supports_click_fish.get() && !def.is_null() && Functions::in_array_objects_objects(&arr!([def.f().command1.get().to_lower_case(), def.f().command2.get().to_lower_case()]).array_of(), &arr!([s("lure").obj(), s("bait").obj(), s("net").obj(), s("harpoon").obj(), s("cage").obj()])) {
                let mut command: Str = s("");
                if item.get_catalog_id() == ItemId::NET.id() || item.get_catalog_id() == ItemId::BIG_NET.id() {
                    command = s("net");
                } else if item.get_catalog_id() == ItemId::FISHING_ROD.id() || item.get_catalog_id() == ItemId::OILY_FISHING_ROD.id() {
                    command = s("bait");
                } else if item.get_catalog_id() == ItemId::FLY_FISHING_ROD.id() {
                    command = s("lure");
                } else if item.get_catalog_id() == ItemId::LOBSTER_POT.id() {
                    command = s("cage");
                } else if item.get_catalog_id() == ItemId::HARPOON.id() {
                    command = s("harpoon");
                }
                if Functions::in_array_object_objects(&command.obj(), &arr!([def.f().command1.get().to_lower_case().obj(), def.f().command2.get().to_lower_case().obj()])) {
                    player.f().click.set(if command.equals_ignore_case(&def.f().command1.get()) { 0 } else { 1 });
                    self.handle_fishing(object, player, player.f().click.get(), &command).await;
                } else {
                    player.message(&s("Nothing interesting happens"));
                }
            }
        })
    }
    pub fn block_use_loc(&self, player: &Player, obj: &GameObject, item: &Item) -> bool {
        if obj.get_id() == 351 || obj.get_id() == 352 || obj.get_id() == 353 || obj.get_id() == 354 {
            return false;
        }
        let def: GameObjectDef = player.get_world().get_server().get_entity_handler().get_game_object_def(obj.get_id());
        if Functions::in_array(item.get_catalog_id(), &Formulae::fishingToolIDs().get()) && !player.get_client_limitations().f().supports_click_fish.get() && !def.is_null() && Functions::in_array_objects_objects(&arr!([def.f().command1.get().to_lower_case(), def.f().command2.get().to_lower_case()]).array_of(), &arr!([s("lure").obj(), s("bait").obj(), s("net").obj(), s("harpoon").obj(), s("cage").obj()])) {
            return true;
        }
        return false;
    }
}
