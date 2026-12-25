// Translated from com.openrsc.server.plugins.authentic.skills.cooking.InvCooking by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub InvCooking(InvCookingFields): Obj, "com.openrsc.server.plugins.authentic.skills.cooking.InvCooking" [UseInvTrigger] {
    }
    methods {
        USE_INV_TRIGGER_ON_USE_INV: for<'b> fn(&'b Obj, &'b Player, Option<i32>, &'b Item, &'b Item) -> Later<'b, ()> = |this, player, inv_index, item1, item2| InvCooking::of(this).on_use_inv(player, inv_index, item1, item2);
        USE_INV_TRIGGER_BLOCK_USE_INV: fn(&Obj, &Player, Option<i32>, &Item, &Item) -> bool = |this, player, inv_index, item1, item2| InvCooking::of(this).block_use_inv(player, inv_index, item1, item2);
    }
}

impl InvCooking {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn on_use_inv<'a>(&'a self, player: &'a Player, inv_index: Option<i32>, item1: &'a Item, item2: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if item1.get_catalog_id() == ItemId::CAKE_TIN.id() || item2.get_catalog_id() == ItemId::CAKE_TIN.id() {
                if item1.get_catalog_id() == ItemId::EGG.id() || item2.get_catalog_id() == ItemId::EGG.id() || item1.get_catalog_id() == ItemId::MILK.id() || item2.get_catalog_id() == ItemId::MILK.id() || item1.get_catalog_id() == ItemId::POT_OF_FLOUR.id() || item2.get_catalog_id() == ItemId::POT_OF_FLOUR.id() {
                    if player.get_skills().get_level(Skill::COOKING().get().id().unwrap()) < 40 {
                        player.message(&s("You need level 40 cooking to do this"));
                        return;
                    }
                    if player.get_carried_items().has_catalog_id(ItemId::EGG.id()) && player.get_carried_items().has_catalog_id(ItemId::MILK.id()) && player.get_carried_items().has_catalog_id(ItemId::POT_OF_FLOUR.id()) && player.get_carried_items().has_catalog_id(ItemId::CAKE_TIN.id()) {
                        if player.get_carried_items().remove(&Item::new(ItemId::EGG.id())) > -1 && player.get_carried_items().remove(&Item::new(ItemId::MILK.id())) > -1 && player.get_carried_items().remove(&Item::new(ItemId::POT_OF_FLOUR.id())) > -1 && player.get_carried_items().remove(&Item::new(ItemId::CAKE_TIN.id())) > -1 {
                            player.get_carried_items().get_inventory().add(&Item::new(ItemId::POT.id()));
                            player.get_carried_items().get_inventory().add(&Item::new(ItemId::UNCOOKED_CAKE.id()));
                            player.player_server_message(MessageType::QUEST, &s("You mix some milk, flour, and egg together into a cake mixture"));
                        }
                    } else {
                        if !player.get_carried_items().has_catalog_id(ItemId::EGG.id()) {
                            player.player_server_message(MessageType::QUEST, &s("I also need an egg to make a cake"));
                        } else if !player.get_carried_items().has_catalog_id(ItemId::MILK.id()) {
                            player.player_server_message(MessageType::QUEST, &s("I also need some milk to make a cake"));
                        } else if !player.get_carried_items().has_catalog_id(ItemId::POT_OF_FLOUR.id()) {
                            player.player_server_message(MessageType::QUEST, &s("I also need some flour to make a cake"));
                        }
                    }
                }
                return;
            }
            if item1.get_catalog_id() == ItemId::GRAPES.id() && item2.get_catalog_id() == ItemId::JUG_OF_WATER.id() || item1.get_catalog_id() == ItemId::JUG_OF_WATER.id() && item2.get_catalog_id() == ItemId::GRAPES.id() {
                if 1289 < ItemId::CHEESE.id() {
                    player.get_carried_items().remove(&Item::new(ItemId::JUG_OF_WATER.id()));
                    player.get_carried_items().remove(&Item::new(ItemId::GRAPES.id()));
                    Functions::delay_1(5).await;
                    player.player_server_message(MessageType::QUEST, &s("You add some grapes to the jug"));
                    player.get_carried_items().get_inventory().add(&Item::new(ItemId::BAD_OR_UNFERMENTED_WINE.id()));
                    return;
                }
                if player.get_skills().get_level(Skill::COOKING().get().id().unwrap()) < 35 {
                    player.message(&s("You need level 35 cooking to do this"));
                    return;
                }
                if player.get_carried_items().get_inventory().contains(item1) && player.get_carried_items().get_inventory().contains(item2) {
                    if player.get_skills().get_level(Skill::COOKING().get().id().unwrap()) < 35 {
                        player.player_server_message(MessageType::QUEST, &s("You need level 35 cooking to do this"));
                        return;
                    }
                    player.player_server_message(MessageType::QUEST, &s("You squeeze the grapes into the jug"));
                    player.get_carried_items().remove(&Item::new(ItemId::JUG_OF_WATER.id()));
                    player.get_carried_items().remove(&Item::new(ItemId::GRAPES.id()));
                    Functions::delay_1(5).await;
                    if Formulae::good_wine(player.get_skills().get_level(Skill::COOKING().get().id().unwrap())) {
                        player.player_server_message(MessageType::QUEST, &s("You make some nice wine"));
                        player.get_carried_items().get_inventory().add(&Item::new(ItemId::WINE.id()));
                        player.inc_exp(Skill::COOKING().get().id().unwrap(), 440, true);
                    } else {
                        player.player_server_message(MessageType::QUEST, &s("You accidentally make some bad wine"));
                        player.get_carried_items().get_inventory().add(&Item::new(ItemId::BAD_OR_UNFERMENTED_WINE.id()));
                    }
                }
            } else if self.is_water_item(item1) && item2.get_catalog_id() == ItemId::POT_OF_FLOUR.id() || item1.get_catalog_id() == ItemId::POT_OF_FLOUR.id() && self.is_water_item(item2) {
                let water_container: i32 = if self.is_water_item(item1) { item1.get_catalog_id() } else { item2.get_catalog_id() };
                player.message(&s("What would you like to make?"));
                let options: List<Str> = List::<Str>::new();
                let max_item_id: i32 = 1289;
                options.add(&s("Bread dough"));
                if MathUtil::max_unsigned(max_item_id, ItemId::PASTRY_DOUGH.id()) == max_item_id {
                    options.add(&s("Pastry dough"));
                }
                if MathUtil::max_unsigned(max_item_id, ItemId::PIZZA_BASE.id()) == max_item_id {
                    options.add(&s("Pizza dough"));
                }
                if MathUtil::max_unsigned(max_item_id, ItemId::UNCOOKED_PITTA_BREAD.id()) == max_item_id {
                    options.add(&s("Pitta dough"));
                }
                let final_options: Array<Str> = Array::<Str>::new(options.size());
                let option: i32 = Functions::multi(player, &options.to_array_in(&final_options)).await;
                if option < 0 || option > final_options.len() {
                    return;
                }
                let mut product_id: i32 = -1;
                if option == 0 {
                    product_id = ItemId::BREAD_DOUGH.id();
                } else if option == 1 {
                    product_id = ItemId::PASTRY_DOUGH.id();
                } else if option == 2 {
                    product_id = ItemId::PIZZA_BASE.id();
                } else if option == 3 {
                    product_id = ItemId::UNCOOKED_PITTA_BREAD.id();
                    if !Functions::config().f().member_world.get() {
                        player.message(&s("This feature is members only"));
                        return;
                    }
                }
                if player.get_carried_items().remove(&Item::new(water_container)) != -1 && player.get_carried_items().remove(&Item::new(ItemId::POT_OF_FLOUR.id())) != -1 && product_id > -1 {
                    let mut empty_container: i32 = 0;
                    if water_container == ItemId::BUCKET_OF_WATER.id() {
                        empty_container = ItemId::BUCKET.id();
                    } else if water_container == ItemId::JUG_OF_WATER.id() {
                        empty_container = ItemId::JUG.id();
                    }
                    Functions::give(player, ItemId::POT.id(), 1);
                    Functions::give(player, empty_container, 1);
                    Functions::give(player, product_id, 1);
                    player.player_server_message(MessageType::QUEST, &cat!("You mix the water and flour to make some ", Item::new_int_int(product_id, 1).get_def(&player.get_world()).get_name().to_lower_case()));
                }
            } else if self.is_valid_cooking(item1, item2) {
                self.handle_combine_cooking(player, item1, item2);
            }
        })
    }
    pub fn handle_combine_cooking(&self, player: &Player, item_one: &Item, item_two: &Item) {
        let mut combine: InvCookingCombineCooking = null();
        if (item_one.get_catalog_id() == ItemId::PIZZA_BASE.id() || item_two.get_catalog_id() == ItemId::PIZZA_BASE.id()) && (item_one.get_catalog_id() == ItemId::CHEESE.id() || item_two.get_catalog_id() == ItemId::CHEESE.id()) {
            player.player_server_message(MessageType::QUEST, &s("I should add the tomato first"));
            return;
        }
        for c in InvCookingCombineCooking::values().each() {
            if c.is_valid(item_one.get_catalog_id(), item_two.get_catalog_id()) {
                combine = c;
            }
        }
        if player.get_skills().get_level(Skill::COOKING().get().id().unwrap()) < combine.f().required_level.get() {
            player.player_server_message(MessageType::QUEST, &cat!("You need level ", combine.f().required_level.get(), " cooking to do this"));
            return;
        }
        if combine.f().result_item.get() == ItemId::TOMATO_MIXTURE.id() || combine.f().result_item.get() == ItemId::ONION_MIXTURE.id() || combine.f().result_item.get() == ItemId::ONION_AND_TOMATO_MIXTURE.id() || combine.f().result_item.get() == ItemId::TASTY_UGTHANKI_KEBAB.id() {
            if !player.get_carried_items().has_catalog_id(ItemId::KNIFE.id()) {
                player.message(&s("You need a knife in order to cut this"));
                return;
            }
        }
        if player.get_carried_items().remove(&Item::new(combine.f().item_id.get())) != -1 && player.get_carried_items().remove(&Item::new(combine.f().item_id_other.get())) != -1 {
            if combine.f().result_item.get() == ItemId::TASTY_UGTHANKI_KEBAB.id() && DataConversions::random(0, 31) < 1 {
                Functions::give(player, ItemId::UGTHANKI_KEBAB.id(), 1);
                player.player_server_message(MessageType::QUEST, &s("You make a dodgy looking ugthanki kebab"));
                return;
            }
            if combine.f().messages.get().len() > 1 {
                Functions::mes(&arr!([combine.f().messages.get().at(0)]));
            } else {
                player.message(&combine.f().messages.get().at(0));
            }
            Functions::give(player, combine.f().result_item.get(), 1);
            player.inc_exp(Skill::COOKING().get().id().unwrap(), combine.f().experience.get(), true);
            if combine.f().messages.get().len() > 1 {
                player.player_server_message(MessageType::QUEST, &combine.f().messages.get().at(1));
            }
            if combine.f().messages.get().len() > 2 {
                player.player_server_message(MessageType::QUEST, &combine.f().messages.get().at(2));
            }
        }
    }
    pub fn is_valid_cooking(&self, item_one: &Item, item_two: &Item) -> bool {
        for c in InvCookingCombineCooking::values().each() {
            if c.is_valid(item_one.get_catalog_id(), item_two.get_catalog_id()) {
                return true;
            }
        }
        return false;
    }
    pub fn is_water_item(&self, item: &Item) -> bool {
        return item.get_catalog_id() == ItemId::BUCKET_OF_WATER.id() || item.get_catalog_id() == ItemId::JUG_OF_WATER.id();
    }
    pub fn block_use_inv(&self, player: &Player, inv_index: Option<i32>, item1: &Item, item2: &Item) -> bool {
        if item1.get_catalog_id() == ItemId::CAKE_TIN.id() || item2.get_catalog_id() == ItemId::CAKE_TIN.id() {
            return true;
        }
        if item1.get_catalog_id() == ItemId::GRAPES.id() && item2.get_catalog_id() == ItemId::JUG_OF_WATER.id() || item1.get_catalog_id() == ItemId::JUG_OF_WATER.id() && item2.get_catalog_id() == ItemId::GRAPES.id() {
            return true;
        }
        if self.is_water_item(item1) && item2.get_catalog_id() == ItemId::POT_OF_FLOUR.id() || item1.get_catalog_id() == ItemId::POT_OF_FLOUR.id() && self.is_water_item(item2) {
            return true;
        }
        return self.is_valid_cooking(item1, item2);
    }
}

java_enum! {
    pub InvCookingCombineCooking(InvCookingCombineCookingFields) "com.openrsc.server.plugins.authentic.skills.cooking.InvCooking$CombineCooking" [] {
        item_id: i32,
        item_id_other: i32,
        result_item: i32,
        experience: i32,
        required_level: i32,
        messages: Array<Str>,
    }
    constants {
        OOMLIE_MEAT_PARCEL = 0 => |it| it.init(ItemId::RAW_OOMLIE_MEAT.id(), ItemId::PALM_TREE_LEAF.id(), ItemId::RAW_OOMLIE_MEAT_PARCEL.id(), 40, 50, &arr!([s("You carefully construct a small parcel out of the palm leaf."), s("You place the delicate Oomlie meat inside."), s("The palm leaf should protect the meat from being burnt.")]));
        TOMATO_MIX = 1 => |it| it.init(ItemId::TOMATO.id(), ItemId::BOWL.id(), ItemId::TOMATO_MIXTURE.id(), 0, 58, &arr!([s("You cut the tomato into the bowl")]));
        TOMATO_ONION_MIX = 2 => |it| it.init(ItemId::ONION.id(), ItemId::TOMATO_MIXTURE.id(), ItemId::ONION_AND_TOMATO_MIXTURE.id(), 0, 58, &arr!([s("You cut the onion into the tomato mixture")]));
        ONION_MIX = 3 => |it| it.init(ItemId::ONION.id(), ItemId::BOWL.id(), ItemId::ONION_MIXTURE.id(), 0, 58, &arr!([s("You cut the onion into the bowl")]));
        ONION_TOMATO_MIX = 4 => |it| it.init(ItemId::TOMATO.id(), ItemId::ONION_MIXTURE.id(), ItemId::ONION_AND_TOMATO_MIXTURE.id(), 0, 58, &arr!([s("You cut the tomato into the onion mixture")]));
        UGTHANKI_MIX = 5 => |it| it.init(ItemId::COOKED_UGTHANKI_MEAT.id(), ItemId::ONION_AND_TOMATO_MIXTURE.id(), ItemId::ONION_AND_TOMATO_AND_UGTHANKI_MIX.id(), 0, 58, &arr!([s("You cut the ugthanki meat into the tomato and onion mixture")]));
        TASTY_UGTHANKI_KEBAB = 6 => |it| it.init(ItemId::ONION_AND_TOMATO_AND_UGTHANKI_MIX.id(), ItemId::PITTA_BREAD.id(), ItemId::TASTY_UGTHANKI_KEBAB.id(), 480, 58, &arr!([s("You make a delicious ugthanki kebab")]));
        INCOMPLETE_STEW = 7 => |it| it.init(ItemId::POTATO.id(), ItemId::BOWL_OF_WATER.id(), ItemId::INCOMPLETE_STEW_POTATO.id(), 0, 25, &arr!([s("You cut up the potato and put it into the bowl")]));
        INCOMPLETE_STEW_MEAT = 8 => |it| it.init(ItemId::COOKEDMEAT.id(), ItemId::BOWL_OF_WATER.id(), ItemId::INCOMPLETE_STEW_MEAT.id(), 0, 25, &arr!([s("You cut up the meat and put it into the bowl")]));
        UNCOOKED_STEW_MEAT = 9 => |it| it.init(ItemId::POTATO.id(), ItemId::INCOMPLETE_STEW_MEAT.id(), ItemId::UNCOOKED_STEW.id(), 0, 25, &arr!([s("You cut up the potato and put it into the stew")]));
        UNCOOKED_STEW = 10 => |it| it.init(ItemId::COOKEDMEAT.id(), ItemId::INCOMPLETE_STEW_POTATO.id(), ItemId::UNCOOKED_STEW.id(), 0, 25, &arr!([s("You cut up the meat and put it into the stew")]));
        UNCOOKED_CURRY = 11 => |it| it.init(ItemId::SPICE.id(), ItemId::UNCOOKED_STEW.id(), ItemId::UNCOOKED_CURRY.id(), 0, 60, &arr!([s("You add spice to the stew and make a curry")]));
        PIE_SHELL = 12 => |it| it.init(ItemId::PASTRY_DOUGH.id(), ItemId::PIE_DISH.id(), ItemId::PIE_SHELL.id(), 0, 1, &arr!([s("You put the dough in the pie dish to make a pie shell")]));
        UNCOOKED_APPLEPIE = 13 => |it| it.init(ItemId::PIE_SHELL.id(), ItemId::COOKING_APPLE.id(), ItemId::UNCOOKED_APPLE_PIE.id(), 0, 30, &arr!([s("You fill your pie with apples")]));
        UNCOOKED_MEATPIE = 14 => |it| it.init(ItemId::PIE_SHELL.id(), ItemId::COOKEDMEAT.id(), ItemId::UNCOOKED_MEAT_PIE.id(), 0, 20, &arr!([s("You fill your pie with meat")]));
        UNCOOKED_REDBERRYPIE = 15 => |it| it.init(ItemId::PIE_SHELL.id(), ItemId::REDBERRIES.id(), ItemId::UNCOOKED_REDBERRY_PIE.id(), 0, 10, &arr!([s("You fill your pie with redberries")]));
        CHOCOLATE_CAKE = 16 => |it| it.init(ItemId::CHOCOLATE_BAR.id(), ItemId::CAKE.id(), ItemId::CHOCOLATE_CAKE.id(), 0, 50, &arr!([s("You make a chocolate cake!")]));
        INCOMPLETE_PIZZA = 17 => |it| it.init(ItemId::PIZZA_BASE.id(), ItemId::TOMATO.id(), ItemId::INCOMPLETE_PIZZA.id(), 0, 35, &arr!([s("You add tomato to the pizza")]));
        UNCOOKED_PIZZA = 18 => |it| it.init(ItemId::INCOMPLETE_PIZZA.id(), ItemId::CHEESE.id(), ItemId::UNCOOKED_PIZZA.id(), 0, 35, &arr!([s("You add cheese to the pizza")]));
        MEAT_PIZZA = 19 => |it| it.init(ItemId::COOKEDMEAT.id(), ItemId::PLAIN_PIZZA.id(), ItemId::MEAT_PIZZA.id(), 0, 45, &arr!([s("You add the meat to the pizza")]));
        ANCHOVIE_PIZZA = 20 => |it| it.init(ItemId::PLAIN_PIZZA.id(), ItemId::ANCHOVIES.id(), ItemId::ANCHOVIE_PIZZA.id(), 0, 55, &arr!([s("You add the anchovies to the pizza")]));
        PINEAPPLERINGS_PIZZA = 21 => |it| it.init(ItemId::PLAIN_PIZZA.id(), ItemId::PINEAPPLE_RING.id(), ItemId::PINEAPPLE_PIZZA.id(), 0, 65, &arr!([s("You add the pineapple to the pizza")]));
        PINEAPPLECHUNCKS_PIZZA = 22 => |it| it.init(ItemId::PLAIN_PIZZA.id(), ItemId::PINEAPPLE_CHUNKS.id(), ItemId::PINEAPPLE_PIZZA.id(), 0, 65, &arr!([s("You add the pineapple to the pizza")]));
        FLOUR_POT = 23 => |it| it.init(ItemId::FLOUR.id(), ItemId::POT.id(), ItemId::POT_OF_FLOUR.id(), 0, 1, &arr!([s("You put the flour in the pot")]));
    }
}

impl InvCookingCombineCooking {
    pub fn init(&self, item_one: i32, item_two: i32, result_item: i32, experience: i32, level: i32, messages: &Array<Str>) {
        self.f().item_id.set(item_one);
        self.f().item_id_other.set(item_two);
        self.f().result_item.set(result_item);
        self.f().experience.set(experience);
        self.f().required_level.set(level);
        self.f().messages.set(messages.clone());
    }
    pub fn is_valid(&self, i: i32, is: i32) -> bool {
        return self.f().item_id.get() == i && self.f().item_id_other.get() == is || self.f().item_id_other.get() == i && self.f().item_id.get() == is;
    }
}
