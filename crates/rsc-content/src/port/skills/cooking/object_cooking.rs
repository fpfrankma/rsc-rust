// Translated from com.openrsc.server.plugins.authentic.skills.cooking.ObjectCooking by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub ObjectCooking(ObjectCookingFields): Obj, "com.openrsc.server.plugins.authentic.skills.cooking.ObjectCooking" [UseLocTrigger] {
    }
    methods {
        USE_LOC_TRIGGER_ON_USE_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Item) -> Later<'b, ()> = |this, owner, object, item| ObjectCooking::of(this).on_use_loc(owner, object, item);
        USE_LOC_TRIGGER_BLOCK_USE_LOC: fn(&Obj, &Player, &GameObject, &Item) -> bool = |this, player, obj, item| ObjectCooking::of(this).block_use_loc(player, obj, item);
    }
}

impl ObjectCooking {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn on_use_loc<'a>(&'a self, owner: &'a Player, object: &'a GameObject, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if object.get_id() == SceneryId::COOKS_RANGE.id() && owner.get_quest_stage(ServerConstantsQuests::COOKS_ASSISTANT) > -1 {
                let cook: Npc = Functions::ifnearvisnpc(owner, NpcId::COOK.id(), 20);
                if !cook.is_null() {
                    Functions::npcsay(owner, &cook, &arr!([s("Hey! Who said you could use that?")])).await;
                }
            } else {
                self.handle_cooking(item, owner, object).await;
            }
        })
    }
    pub fn handle_cooking<'a>(&'a self, item: &'a Item, player: &'a Player, object: &'a GameObject) -> Later<'a, ()> {
        Box::pin(async move {
            if object.get_id() == SceneryId::RANGE_TUTORIAL_ISLAND.id() {
                if item.get_catalog_id() == ItemId::RAW_RAT_MEAT.id() {
                    Functions::thinkbubble(item);
                    player.play_sound(&s("cooking"));
                    player.player_server_message(MessageType::QUEST, &s("You cook the meat on the stove..."));
                    if player.get_cache().has_key(&s("tutorial")) && player.get_cache().get_int(&s("tutorial")) == 25 {
                        player.player_server_message(MessageType::QUEST, &s("You accidentally burn the meat"));
                        player.get_carried_items().remove(&Item::new(ItemId::RAW_RAT_MEAT.id()));
                        player.get_carried_items().get_inventory().add(&Item::new(ItemId::BURNTMEAT.id()));
                        Functions::delay().await;
                        Functions::mes(&arr!([s("sometimes you will burn food")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("As your cooking level increases this will happen less")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("Now speak to the cooking instructor again")]));
                        Functions::delay_1(3).await;
                        player.get_cache().set(&s("tutorial"), 30);
                    } else if player.get_cache().has_key(&s("tutorial")) && player.get_cache().get_int(&s("tutorial")) == 30 {
                        let cooking_def: ItemCookingDef = item.get_cooking_def(&player.get_world());
                        player.player_server_message(MessageType::QUEST, &s("The meat is now nicely cooked"));
                        Functions::mes(&arr!([s("Now speak to the cooking instructor again")]));
                        Functions::delay_1(3).await;
                        player.inc_exp(Skill::COOKING().get().id().unwrap(), cooking_def.get_exp(), true);
                        player.get_cache().set(&s("tutorial"), 31);
                        player.get_carried_items().remove(&Item::new(ItemId::RAW_RAT_MEAT.id()));
                        player.get_carried_items().get_inventory().add(&Item::new(ItemId::COOKEDMEAT.id()));
                    } else {
                        player.player_server_message(MessageType::QUEST, &s("You accidentally burn the meat"));
                        player.get_carried_items().remove(&Item::new(ItemId::RAW_RAT_MEAT.id()));
                        player.get_carried_items().get_inventory().add(&Item::new(ItemId::BURNTMEAT.id()));
                    }
                } else {
                    player.message(&s("Nothing interesting happens"));
                }
                return;
            } else if item.get_catalog_id() == ItemId::RAW_OOMLIE_MEAT.id() {
                if object.get_id() == SceneryId::FIRE.id() || object.get_id() == SceneryId::FIREPLACE.id() {
                    Functions::mes(&arr!([s("You cook the meat on the fire...")]));
                    Functions::delay_1(3).await;
                } else {
                    Functions::mes(&arr!([s("You cook the meat on the stove...")]));
                    Functions::delay_1(3).await;
                }
                Functions::delay_1(2).await;
                player.get_carried_items().remove(&Item::new(ItemId::RAW_OOMLIE_MEAT.id()));
                Functions::give(player, ItemId::BURNTMEAT.id(), 1);
                Functions::mes(&arr!([s("This meat is too delicate to cook like this.")]));
                Functions::delay_1(2).await;
                Functions::mes(&arr!([s("Perhaps you can wrap something around it to protect it from the heat.")]));
                Functions::delay_1(2).await;
            } else if item.get_catalog_id() == ItemId::POISON.id() && object.get_id() == SceneryId::RANGE_CARNILLEAN.id() && object.get_x() == 618 && object.get_y() == 3453 {
                if player.get_quest_stage(ServerConstantsQuests::THE_HAZEEL_CULT) == 3 && player.get_cache().has_key(&s("evil_side")) {
                    Functions::mes(&arr!([s("you poor the poison into the hot pot")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("the poison desolves into the soup")]));
                    Functions::delay_1(3).await;
                    player.get_carried_items().remove(&Item::new(ItemId::POISON.id()));
                    player.update_quest_stage(ServerConstantsQuests::THE_HAZEEL_CULT, 4);
                } else {
                    player.message(&s("nothing interesting happens"));
                }
            } else if item.get_catalog_id() == ItemId::UNCOOKED_SWAMP_PASTE.id() {
                self.cook_method(player, ItemId::UNCOOKED_SWAMP_PASTE.id(), ItemId::SWAMP_PASTE.id(), false, &arr!([s("you warm the paste over the fire"), s("it thickens into a sticky goo")]));
            } else if item.get_catalog_id() == ItemId::SEAWEED.id() {
                self.cook_method(player, ItemId::SEAWEED.id(), ItemId::SODA_ASH.id(), true, &arr!([cat!("You put the seaweed on the ", object.get_game_object_def().get_name().to_lower_case()), s("The seaweed burns to ashes")]));
            } else if item.get_catalog_id() == ItemId::COOKEDMEAT.id() {
                if player.get_quest_stage(ServerConstantsQuests::WITCHS_POTION) != -1 {
                    Functions::thinkbubble(item);
                    Functions::mes(&arr!([self.cooking_on_message(player, item, object, false)]));
                    Functions::delay_1(3).await;
                    player.get_carried_items().remove(&Item::new(ItemId::COOKEDMEAT.id()));
                    Functions::give(player, ItemId::BURNTMEAT.id(), 1);
                    player.player_server_message(MessageType::QUEST, &s("you burn the meat"));
                } else {
                    player.message(&s("Nothing interesting happens"));
                }
            } else if item.get_catalog_id() == ItemId::NECRONOMICON.id() {
                return;
            } else {
                let cooking_def: ItemCookingDef = item.get_cooking_def(&player.get_world());
                if cooking_def.is_null() {
                    player.message(&s("Nothing interesting happens"));
                    return;
                }
                if player.get_skills().get_level(Skill::COOKING().get().id().unwrap()) < cooking_def.get_req_level() {
                    let mut item_name: Str = item.get_def(&player.get_world()).get_name().to_lower_case();
                    item_name = if item_name.starts_with(&s("raw ")) { item_name.substring_from(4) } else { if item_name.starts_with(&s("uncooked ")) { item_name.substring_from(9) } else { item_name.clone() } };
                    player.player_server_message(MessageType::QUEST, &cat!("You need a cooking level of ", cooking_def.get_req_level(), " to cook ", item_name));
                    return;
                }
                let mut need_oven: bool = false;
                let mut time_to_cook: i32 = 3;
                if self.is_oven_food(item) {
                    need_oven = true;
                    time_to_cook = 5;
                }
                if player.get_carried_items().get_equipment().has_equipped(ItemId::COOKING_CAPE.id()) {
                    time_to_cook = ((time_to_cook as f64) * (0.7)) as i32;
                }
                if (object.get_id() == SceneryId::FIRE.id() || object.get_id() == SceneryId::FIREPLACE.id()) && need_oven {
                    player.player_server_message(MessageType::QUEST, &s("You need a proper oven to cook this"));
                    return;
                }
                if item.get_catalog_id() == ItemId::RAW_OOMLIE_MEAT_PARCEL.id() {
                    player.message(&s("You prepare to cook the Oomlie meat parcel."));
                } else {
                    player.message(&self.cooking_on_message(player, item, object, need_oven));
                }
                let mut repeat: i32 = 1;
                Functions::startbatch(repeat);
                self.batch_cooking(player, item, time_to_cook, &cooking_def, object).await;
            }
        })
    }
    pub fn batch_cooking<'a>(&'a self, player: &'a Player, item: &'a Item, time_to_cook: i32, cooking_def: &'a ItemCookingDef, game_object: &'a GameObject) -> Later<'a, ()> {
        Box::pin(async move {
            let mut item = item.clone();
            if game_object.is_removed() {
                return;
            }
            if player.get_skills().get_level(Skill::COOKING().get().id().unwrap()) < cooking_def.get_req_level() {
                let mut item_name: Str = item.get_def(&player.get_world()).get_name().to_lower_case();
                item_name = if item_name.starts_with(&s("raw ")) { item_name.substring_from(4) } else { if item_name.starts_with(&s("uncooked ")) { item_name.substring_from(9) } else { item_name.clone() } };
                player.player_server_message(MessageType::QUEST, &cat!("You need a cooking level of ", cooking_def.get_req_level(), " to cook ", item_name));
                return;
            }
            let cooked_food: Item = Item::new(cooking_def.get_cooked_id());
            item = player.get_carried_items().get_inventory().get(player.get_carried_items().get_inventory().get_last_index_by_id_2(item.get_catalog_id(), &Optional::of(&Some(false))));
            if item.is_null() {
                return;
            }
            Functions::thinkbubble(&item);
            player.play_sound(&s("cooking"));
            Functions::delay_1(time_to_cook).await;
            if player.get_carried_items().remove(&item) > -1 {
                if !Formulae::burn_food(player, item.get_catalog_id(), player.get_skills().get_level(Skill::COOKING().get().id().unwrap())) || item.get_catalog_id() == ItemId::RAW_LAVA_EEL.id() || item.get_catalog_id() == ItemId::UNCOOKED_PITTA_BREAD.id() && player.get_skills().get_level(Skill::COOKING().get().id().unwrap()) >= 58 {
                    player.get_carried_items().get_inventory().add(&cooked_food);
                    player.message(&self.cooked_message(player, &cooked_food, self.is_oven_food(&item)));
                    player.inc_exp(Skill::COOKING().get().id().unwrap(), cooking_def.get_exp(), true);
                } else {
                    player.get_carried_items().get_inventory().add(&Item::new(cooking_def.get_burned_id()));
                    if cooked_food.get_catalog_id() == ItemId::COOKEDMEAT.id() {
                        player.player_server_message(MessageType::QUEST, &s("You accidentally burn the meat"));
                    } else {
                        let mut food: Str = cooked_food.get_def(&player.get_world()).get_name().to_lower_case();
                        food = if food.contains(&s("pie")) { s("pie") } else { food.clone() };
                        player.player_server_message(MessageType::QUEST, &cat!("You accidentally burn the ", food));
                    }
                }
                Functions::updatebatch();
                if !Functions::ifinterrupted() && !Functions::isbatchcomplete() {
                    Functions::delay().await;
                    self.batch_cooking(player, &item, time_to_cook, cooking_def, game_object).await;
                }
            }
        })
    }
    pub fn block_use_loc(&self, player: &Player, obj: &GameObject, item: &Item) -> bool {
        let ids: Array<i32> = arr!([SceneryId::FIRE.id(), SceneryId::RANGE.id(), SceneryId::COOKS_RANGE.id(), SceneryId::FIREPLACE.id(), SceneryId::RANGE_CARNILLEAN.id(), SceneryId::RANGE_TUTORIAL_ISLAND.id()]);
        Arrays::sort(&ids);
        if (item.get_catalog_id() == ItemId::RAW_OOMLIE_MEAT.id() || item.get_catalog_id() == ItemId::SEAWEED.id() || item.get_catalog_id() == ItemId::UNCOOKED_SWAMP_PASTE.id() || item.get_catalog_id() == ItemId::COOKEDMEAT.id()) && Arrays::binary_search(&ids, obj.get_id()) >= 0 {
            return true;
        }
        if item.get_catalog_id() == ItemId::POISON.id() && obj.get_id() == SceneryId::RANGE_CARNILLEAN.id() && obj.get_x() == 618 && obj.get_y() == 3453 {
            return true;
        }
        if item.get_catalog_id() == ItemId::GNOMEBATTA_DOUGH.id() || item.get_catalog_id() == ItemId::GNOMEBOWL_DOUGH.id() || item.get_catalog_id() == ItemId::GNOMECRUNCHIE_DOUGH.id() || item.get_catalog_id() == ItemId::GNOMEBATTA.id() || item.get_catalog_id() == ItemId::GNOMEBOWL.id() || item.get_catalog_id() == ItemId::GNOMECRUNCHIE.id() || item.get_catalog_id() == ItemId::FULL_COCKTAIL_GLASS.id() {
            return false;
        }
        if item.get_catalog_id() == ItemId::NECRONOMICON.id() && (obj.get_id() == SceneryId::FIRE.id() || obj.get_id() == SceneryId::FIREPLACE.id()) {
            return true;
        }
        let cooking_def: ItemCookingDef = item.get_cooking_def(&player.get_world());
        return !cooking_def.is_null() && Arrays::binary_search(&ids, obj.get_id()) >= 0;
    }
    pub fn cook_method(&self, player: &Player, item_id: i32, product: i32, has_bubble: bool, messages: &Array<Str>) {
        let mut repeat: i32 = 1;
        Functions::startbatch(repeat);
        self.batch_inedible_cooking(player, item_id, product, has_bubble, messages);
    }
    pub fn batch_inedible_cooking(&self, player: &Player, item_id: i32, product: i32, has_bubble: bool, messages: &Array<Str>) {
        if player.get_carried_items().has_catalog_id_2(item_id, &Optional::of(&Some(false))) {
            if has_bubble {
                Functions::thinkbubble(&Item::new(item_id));
            }
            player.play_sound(&s("cooking"));
            Functions::mes(messages);
            player.get_carried_items().remove(&Item::new(item_id));
            Functions::give(player, product, 1);
        } else {
            player.message(&s("You don't have all the ingredients"));
            return;
        }
        Functions::updatebatch();
        if !Functions::ifinterrupted() && !Functions::isbatchcomplete() {
            self.batch_inedible_cooking(player, item_id, product, has_bubble, messages);
        }
    }
    pub fn cooking_on_message(&self, player: &Player, item: &Item, object: &GameObject, needs_oven: bool) -> Str {
        let mut item_name: Str = item.get_def(&player.get_world()).get_name().to_lower_case();
        item_name = if item_name.starts_with(&s("raw ")) { item_name.substring_from(4) } else { if item_name.contains(&s("pie")) { s("pie") } else { if item_name.starts_with(&s("uncooked ")) { item_name.substring_from(9) } else { item_name.clone() } } };
        let is_gen_meat: bool = Formulae::is_general_meat(item);
        if is_gen_meat {
            item_name = s("meat");
        }
        let mut message: Str = cat!("You cook the ", item_name, " on the ", if object.get_id() == SceneryId::FIRE.id() || object.get_id() == SceneryId::FIREPLACE.id() { s("fire") } else { s("stove") }, if is_gen_meat { s("...") } else { s("") });
        if needs_oven {
            message = cat!("You cook the ", item_name, " in the oven...");
        }
        return message.clone();
    }
    pub fn cooked_message(&self, player: &Player, cooked_food: &Item, needs_oven: bool) -> Str {
        let mut message: Str = cat!("The ", cooked_food.get_def(&player.get_world()).get_name().to_lower_case(), " is now nicely cooked");
        if cooked_food.get_catalog_id() == ItemId::COOKEDMEAT.id() {
            message = s("The meat is now nicely cooked");
        }
        if needs_oven {
            let mut cooked_pastry_food: Str = cooked_food.get_def(&player.get_world()).get_name().to_lower_case();
            cooked_pastry_food = if cooked_pastry_food.contains(&s("pie")) { s("pie") } else { cooked_pastry_food.clone() };
            message = cat!("You remove the ", cooked_pastry_food, " from the oven");
        }
        return message.clone();
    }
    pub fn is_oven_food(&self, item: &Item) -> bool {
        return DataConversions::in_array(&arr!([ItemId::BREAD_DOUGH.id(), ItemId::UNCOOKED_APPLE_PIE.id(), ItemId::UNCOOKED_MEAT_PIE.id(), ItemId::UNCOOKED_REDBERRY_PIE.id(), ItemId::UNCOOKED_PUMPKIN_PIE.id(), ItemId::UNCOOKED_WHITE_PUMPKIN_PIE.id(), ItemId::UNCOOKED_PIZZA.id(), ItemId::UNCOOKED_CAKE.id(), ItemId::UNCOOKED_PITTA_BREAD.id()]), item.get_catalog_id());
    }
}
