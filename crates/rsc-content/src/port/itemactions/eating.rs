// Translated from com.openrsc.server.plugins.authentic.itemactions.Eating by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Eating(EatingFields): Obj, "com.openrsc.server.plugins.authentic.itemactions.Eating" [OpInvTrigger] {
    }
    methods {
        OP_INV_TRIGGER_BLOCK_OP_INV: fn(&Obj, &Player, Option<i32>, &Item, &Str) -> bool = |this, player, inv_index, item, command| Eating::of(this).block_op_inv(player, inv_index, item, command);
        OP_INV_TRIGGER_ON_OP_INV: for<'b> fn(&'b Obj, &'b Player, Option<i32>, &'b Item, &'b Str) -> Later<'b, ()> = |this, player, inv_index, item, command| Eating::of(this).on_op_inv(player, inv_index, item, command);
    }
}

impl Eating {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_op_inv(&self, player: &Player, inv_index: Option<i32>, item: &Item, command: &Str) -> bool {
        return item.is_edible(&player.get_world()) || item.get_catalog_id() == ItemId::ROTTEN_APPLES.id() || item.get_catalog_id() == ItemId::FISH_OIL.id() || item.get_catalog_id() == ItemId::SWEETENED_SLICES.id() || item.get_catalog_id() == ItemId::SWEETENED_CHUNKS.id();
    }
    pub fn on_op_inv<'a>(&'a self, player: &'a Player, inv_index: Option<i32>, item: &'a Item, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if item.is_edible(&player.get_world()) || item.get_catalog_id() == ItemId::ROTTEN_APPLES.id() {
                if item.get_item_status().get_noted() {
                    return;
                }
                let to_remove: Item = player.get_carried_items().get_inventory().get(player.get_carried_items().get_inventory().get_last_index_by_id_2(item.get_catalog_id(), &Optional::of(&Some(false))));
                if player.get_carried_items().remove(&to_remove) == -1 {
                    return;
                }
                ActionSender::send_sound(player, &s("eat"));
                let id: i32 = item.get_catalog_id();
                let mut gave_message: bool = false;
                let send_update: bool = player.get_client_limitations().f().supports_skill_update.get();
                let mut gave_boost: bool = false;
                if id == ItemId::SPECIAL_DEFENSE_CABBAGE.id() || id == ItemId::CABBAGE.id() || id == ItemId::RED_CABBAGE.id() {
                    if id == ItemId::SPECIAL_DEFENSE_CABBAGE.id() {
                        player.player_server_message(MessageType::QUEST, &cat!("You eat the ", item.get_def(&player.get_world()).get_name().to_lower_case()));
                        player.player_server_message(MessageType::QUEST, &s("It seems to taste nicer than normal"));
                        let lv: i32 = player.get_skills().get_max_stat(Skill::DEFENSE().get().id().unwrap());
                        let new_stat: i32 = player.get_skills().get_level(Skill::DEFENSE().get().id().unwrap()) + 1;
                        if new_stat <= lv + 1 {
                            player.get_skills().set_level_3(Skill::DEFENSE().get().id().unwrap(), new_stat, send_update);
                            if !send_update {
                                player.get_skills().send_update_all();
                            }
                        }
                    } else {
                        player.player_server_message(MessageType::QUEST, &cat!("You eat the ", item.get_def(&player.get_world()).get_name().to_lower_case(), ". Yuck!"));
                        player.player_server_message(MessageType::QUEST, &s("It heals some health anyway"));
                    }
                    gave_message = true;
                } else if id == ItemId::KEBAB.id() {
                    self.handle_kebab(player, item).await;
                    return;
                } else if id == ItemId::TASTY_UGTHANKI_KEBAB.id() {
                    self.handle_tasty_kebab(player, item).await;
                    gave_message = true;
                } else if id == ItemId::COOKED_OOMLIE_MEAT_PARCEL.id() {
                    player.player_server_message(MessageType::QUEST, &s("You eat the prepared Oomlie meat in Palm leaf parcel"));
                    player.message(&s("It tastes very gamey !"));
                    gave_message = true;
                } else if id == ItemId::SPINACH_ROLL.id() {
                    player.player_server_message(MessageType::QUEST, &s("You eat the spinach roll"));
                    player.player_server_message(MessageType::QUEST, &s("It tastes a bit weird, but fills you up"));
                } else if id == ItemId::CHOCOLATE_BOMB.id() || id == ItemId::GNOME_WAITER_CHOCOLATE_BOMB.id() {
                    player.player_server_message(MessageType::QUEST, &s("You eat the choc bomb"));
                    player.message(&s("it tastes great"));
                } else if id == ItemId::VEGBALL.id() || id == ItemId::GNOME_WAITER_VEGBALL.id() {
                    player.player_server_message(MessageType::QUEST, &s("You eat the veg ball"));
                    player.message(&s("it tastes quite good"));
                } else if id == ItemId::WORM_HOLE.id() || id == ItemId::GNOME_WAITER_WORM_HOLE.id() {
                    player.player_server_message(MessageType::QUEST, &cat!("You eat the ", item.get_def(&player.get_world()).get_name().to_lower_case()));
                    Functions::say_3(player, &null(), &arr!([s("yuck")])).await;
                    player.message(&s("that was awful"));
                } else if id == ItemId::TANGLED_TOADS_LEGS.id() || id == ItemId::GNOME_WAITER_TANGLED_TOADS_LEGS.id() {
                    player.player_server_message(MessageType::QUEST, &s("You eat the tangled toads legs"));
                    player.message(&s("it tastes.....slimey"));
                } else if id == ItemId::ROCK_CAKE.id() {
                    Functions::mes(&arr!([cat!("You eat the ", item.get_def(&player.get_world()).get_name().to_lower_case())]));
                    Functions::say_3(player, &null(), &arr!([s("Ow! I nearly broke a tooth!")])).await;
                    player.message(&s("You feel strangely heavier and more tired"));
                } else if id == ItemId::EQUA_LEAVES.id() {
                    player.player_server_message(MessageType::QUEST, &s("You eat the leaves..chewy but tasty"));
                } else if id == ItemId::DWELLBERRIES.id() {
                    player.player_server_message(MessageType::QUEST, &s("You eat the berrys..quite tasty"));
                } else if id == ItemId::LEMON.id() {
                    player.player_server_message(MessageType::QUEST, &s("You eat the lemon ..it's very sour"));
                } else if id == ItemId::LEMON_SLICES.id() {
                    player.player_server_message(MessageType::QUEST, &s("You eat the lemon slices ..they're very sour"));
                } else if id == ItemId::DICED_LEMON.id() {
                    player.player_server_message(MessageType::QUEST, &s("You eat the lemon cubes ..they're very sour"));
                } else if id == ItemId::LIME.id() {
                    player.player_server_message(MessageType::QUEST, &s("You eat the lime ..it's quite sour"));
                } else if id == ItemId::LIME_SLICES.id() || id == ItemId::LIME_CHUNKS.id() {
                    player.player_server_message(MessageType::QUEST, &cat!("You eat the ", item.get_def(&player.get_world()).get_name().to_lower_case(), "..they're quite sour"));
                } else if id == ItemId::GRAPEFRUIT.id() {
                    player.player_server_message(MessageType::QUEST, &s("You eat the grapefruit ...it's somewhat bitter"));
                } else if id == ItemId::GRAPEFRUIT_SLICES.id() {
                    player.player_server_message(MessageType::QUEST, &s("You eat the grapefruit slices ...they're somewhat bitter"));
                } else if id == ItemId::DICED_GRAPEFRUIT.id() {
                    player.player_server_message(MessageType::QUEST, &s("You eat the grapefruit cubes ...they're somewhat bitter"));
                } else if id == ItemId::ORANGE.id() {
                    player.player_server_message(MessageType::QUEST, &s("You eat the orange ...yum"));
                } else if id == ItemId::ORANGE_SLICES.id() {
                    player.player_server_message(MessageType::QUEST, &s("You eat the orange slices ...yum"));
                } else if id == ItemId::DICED_ORANGE.id() {
                    player.player_server_message(MessageType::QUEST, &s("You eat the orange cubes ...yum"));
                } else if id == ItemId::FRESH_PINEAPPLE.id() {
                    player.player_server_message(MessageType::QUEST, &s("You eat the pineapple ...yum"));
                } else if id == ItemId::PINEAPPLE_CHUNKS.id() {
                    player.player_server_message(MessageType::QUEST, &s("You eat the pineapple chunks ..yum"));
                } else if id == ItemId::CREAM.id() {
                    player.player_server_message(MessageType::QUEST, &s("You eat the cream..you get some on your nose"));
                } else if id == ItemId::COOKEDMEAT.id() {
                    player.player_server_message(MessageType::QUEST, &s("You eat the meat"));
                } else if id == ItemId::GNOMEBOWL.id() {
                    player.player_server_message(MessageType::QUEST, &s("You eat the gnome bowl"));
                    player.message(&s("it's pretty tastless"));
                    Functions::reset_gnome_cooking(player);
                } else if id == ItemId::GNOMECRUNCHIE.id() {
                    player.player_server_message(MessageType::QUEST, &s("You eat the gnome crunchies"));
                    Functions::reset_gnome_cooking(player);
                } else if id == ItemId::CHEESE_AND_TOMATO_BATTA.id() || id == ItemId::GNOME_WAITER_CHEESE_AND_TOMATO_BATTA.id() {
                    player.player_server_message(MessageType::QUEST, &s("You eat the cheese and tomato batta"));
                    player.message(&s("it's quite tasty"));
                } else if id == ItemId::TOAD_BATTA.id() || id == ItemId::GNOME_WAITER_TOAD_BATTA.id() || id == ItemId::WORM_BATTA.id() || id == ItemId::GNOME_WAITER_WORM_BATTA.id() {
                    player.player_server_message(MessageType::QUEST, &cat!("You eat the ", item.get_def(&player.get_world()).get_name().to_lower_case()));
                    player.message(&s("it's a bit chewy"));
                } else if id == ItemId::FRUIT_BATTA.id() || id == ItemId::GNOME_WAITER_FRUIT_BATTA.id() || id == ItemId::VEG_BATTA.id() || id == ItemId::GNOME_WAITER_VEG_BATTA.id() {
                    player.player_server_message(MessageType::QUEST, &cat!("You eat the ", item.get_def(&player.get_world()).get_name().to_lower_case()));
                    player.message(&s("it's tastes pretty good"));
                } else if id == ItemId::CHOC_CRUNCHIES.id() || id == ItemId::GNOME_WAITER_CHOC_CRUNCHIES.id() || id == ItemId::SPICE_CRUNCHIES.id() || id == ItemId::GNOME_WAITER_SPICE_CRUNCHIES.id() {
                    player.player_server_message(MessageType::QUEST, &cat!("You eat the ", item.get_def(&player.get_world()).get_name().to_lower_case()));
                    player.message(&s("they're very tasty"));
                } else if id == ItemId::WORM_CRUNCHIES.id() || id == ItemId::GNOME_WAITER_WORM_CRUNCHIES.id() || id == ItemId::TOAD_CRUNCHIES.id() || id == ItemId::GNOME_WAITER_TOAD_CRUNCHIES.id() {
                    player.player_server_message(MessageType::QUEST, &cat!("You eat the ", item.get_def(&player.get_world()).get_name().to_lower_case()));
                    player.message(&s("they're a bit chewy"));
                } else if self.eaten_by_parts(player, item) {
                    let item_name: Str = item.get_def(&player.get_world()).get_name().to_lower_case();
                    let mut message: Str = s("");
                    let needle_st: Str = s("half a");
                    let mut orig_name: Str = null();
                    if item_name.contains(&s("pie")) {
                        if item_name.contains(&cat!(needle_st, " ")) {
                            orig_name = item_name.substring_from(7);
                        } else if item_name.contains(&cat!(needle_st, "n ")) {
                            orig_name = item_name.substring_from(8);
                        } else {
                            orig_name = item_name.clone();
                        }
                        message = cat!("You eat half of a", if Functions::starts_with_vowel(&orig_name) { s("n ") } else { s(" ") }, orig_name);
                    } else if item_name.contains(&s("pizza")) {
                        message = s("You eat half of the pizza");
                    } else {
                        let is_chocolate: bool = item_name.contains(&s("chocolate"));
                        if item_name.contains(&s("slice")) {
                            message = cat!("You eat the ", if is_chocolate { s("chocolate slice") } else { s("slice of cake") });
                        } else if item_name.contains(&s("partial")) {
                            message = cat!("You eat some more of the ", if is_chocolate { s("chocolate ") } else { s(" ") }, "cake");
                        } else if item_name.contains(&s("cake")) {
                            message = cat!("You eat part of the ", if is_chocolate { s("chocolate ") } else { s(" ") }, "cake");
                        } else {
                            message = cat!("You eat the ", item_name);
                        }
                    }
                    player.player_server_message(MessageType::QUEST, &message);
                } else if id == ItemId::ROTTEN_APPLES.id() {
                    Functions::mes(&arr!([s("you eat an apple")]));
                    Functions::delay_1(3).await;
                    Functions::say_3(player, &null(), &arr!([s("yuck")])).await;
                    player.message(&s("it's rotten, you spit it out"));
                } else {
                    player.player_server_message(MessageType::QUEST, &cat!("You eat the ", item.get_def(&player.get_world()).get_name().to_lower_case()));
                }
                let heals: bool = player.get_skills().get_level(Skill::HITS().get().id().unwrap()) < player.get_skills().get_max_stat(Skill::HITS().get().id().unwrap());
                if heals {
                    let base_heal: i32 = item.eating_heals(&player.get_world());
                    let extra_heal: i32 = if item.can_level_dependent_heal(&player.get_world()) { player.get_skills().get_max_stat(Skill::COOKING().get().id().unwrap()) / 15 } else { 0 };
                    let mut new_hp: i32 = player.get_skills().get_level(Skill::HITS().get().id().unwrap()) + base_heal + extra_heal + self.hits_cape_heal(player);
                    if new_hp > player.get_skills().get_max_stat(Skill::HITS().get().id().unwrap()) {
                        new_hp = player.get_skills().get_max_stat(Skill::HITS().get().id().unwrap());
                    }
                    player.get_skills().set_level_3(Skill::HITS().get().id().unwrap(), new_hp, send_update);
                }
                if (heals || gave_boost) && !send_update {
                    player.get_skills().send_update_all();
                }
                if heals && !gave_message {
                    player.player_server_message(MessageType::QUEST, &s("It heals some health"));
                }
                self.add_food_result(player, id);
            } else if item.get_catalog_id() == ItemId::FISH_OIL.id() {
                let id: i32 = item.get_catalog_id();
                if player.get_carried_items().remove(&Item::new_int_int(id, 1)) == -1 {
                    return;
                }
                ActionSender::send_sound(player, &s("eat"));
                let send_update: bool = player.get_client_limitations().f().supports_skill_update.get();
                player.player_server_message(MessageType::QUEST, &s("You eat the fish oil"));
                if player.get_skills().get_level(Skill::HITS().get().id().unwrap()) < player.get_skills().get_max_stat(Skill::HITS().get().id().unwrap()) {
                    if DataConversions::random(1, 2) == 1 {
                        let mut new_hp: i32 = player.get_skills().get_level(Skill::HITS().get().id().unwrap()) + 1;
                        if new_hp > player.get_skills().get_max_stat(Skill::HITS().get().id().unwrap()) {
                            new_hp = player.get_skills().get_max_stat(Skill::HITS().get().id().unwrap());
                        }
                        player.get_skills().set_level_3(Skill::HITS().get().id().unwrap(), new_hp, send_update);
                        if !send_update {
                            player.get_skills().send_update_all();
                        }
                        player.player_server_message(MessageType::QUEST, &s("It heals some health"));
                    } else {
                        player.player_server_message(MessageType::QUEST, &s("You don't feel a difference"));
                    }
                }
            } else if item.get_catalog_id() == ItemId::SWEETENED_SLICES.id() || item.get_catalog_id() == ItemId::SWEETENED_CHUNKS.id() {
                let id: i32 = item.get_catalog_id();
                if player.get_carried_items().remove(&Item::new_int_int(id, 1)) == -1 {
                    return;
                }
                ActionSender::send_sound(player, &s("eat"));
                let send_update: bool = player.get_client_limitations().f().supports_skill_update.get();
                player.player_server_message(MessageType::QUEST, &s("You eat the sweetened fruit"));
                if player.get_skills().get_level(Skill::HITS().get().id().unwrap()) < player.get_skills().get_max_stat(Skill::HITS().get().id().unwrap()) {
                    let mut new_hp: i32 = player.get_skills().get_level(Skill::HITS().get().id().unwrap()) + DataConversions::random(1, 2);
                    if new_hp > player.get_skills().get_max_stat(Skill::HITS().get().id().unwrap()) {
                        new_hp = player.get_skills().get_max_stat(Skill::HITS().get().id().unwrap());
                    }
                    player.get_skills().set_level_3(Skill::HITS().get().id().unwrap(), new_hp, send_update);
                    if !send_update {
                        player.get_skills().send_update_all();
                    }
                    player.player_server_message(MessageType::QUEST, &s("It heals some health"));
                }
            }
        })
    }
    pub fn get_max_boost(&self, player: &Player, affected_stat: i32, percentage_increase: i32, modifier: i32) -> i32 {
        let max_stat: i32 = player.get_skills().get_max_stat(affected_stat);
        let max_boost_stat: i32 = max_stat + DataConversions::round_up((player.get_skills().get_max_stat(affected_stat) as f64) / 100.0 * (percentage_increase as f64)) + modifier;
        return max_boost_stat;
    }
    pub fn handle_kebab<'a>(&'a self, player: &'a Player, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            let rand: i32 = DataConversions::random(0, 31);
            let send_update: bool = player.get_client_limitations().f().supports_skill_update.get();
            player.player_server_message(MessageType::QUEST, &s("You eat the Kebab"));
            let mut hp_restored: i32 = 0;
            if rand == 0 {
                player.player_server_message(MessageType::QUEST, &s("That tasted a bit dodgy"));
                player.message(&s("You feel a bit ill"));
                if player.get_skills().get_level(Skill::HITS().get().id().unwrap()) > 2 {
                    let dmg: i32 = DataConversions::random(2, 4);
                    let new_hp: i32 = i32::max(player.get_skills().get_level(Skill::HITS().get().id().unwrap()) - dmg, 1);
                    player.get_skills().set_level_3(Skill::HITS().get().id().unwrap(), new_hp, send_update);
                    if !send_update {
                        player.get_skills().send_update_all();
                    }
                }
            } else if rand <= 1 {
                player.player_server_message(MessageType::QUEST, &s("Wow that was an amazing kebab!"));
                player.message(&s("You feel slightly invigorated"));
                let boost: i32 = DataConversions::random(1, 3);
                let skills: Array<i32> = arr!([Skill::ATTACK().get().id().unwrap(), Skill::STRENGTH().get().id().unwrap(), Skill::DEFENSE().get().id().unwrap()]);
                let mut boosted: bool = false;
                for skill in skills.each() {
                    if player.get_skills().get_level(skill) <= player.get_skills().get_max_stat(skill) {
                        player.get_skills().set_level_3(skill, player.get_skills().get_level(skill) + boost, send_update);
                        boosted = true;
                    }
                }
                if !send_update && boosted {
                    player.get_skills().send_update_all();
                }
                hp_restored = 30;
            } else if rand <= 8 {
                player.player_server_message(MessageType::QUEST, &s("That was a good kebab"));
                Functions::delay_1(2).await;
                player.message(&s("You feel a lot better"));
                hp_restored = DataConversions::random(10, 20);
            } else if rand <= 28 {
                player.player_server_message(MessageType::QUEST, &s("It heals some health"));
                hp_restored = player.get_skills().get_max_stat(Skill::HITS().get().id().unwrap()) * 10 / 100;
            } else {
                player.player_server_message(MessageType::QUEST, &s("The kebab didn't seem to do a lot"));
                hp_restored = 0;
            }
            if hp_restored > 0 && player.get_skills().get_level(Skill::HITS().get().id().unwrap()) < player.get_skills().get_max_stat(Skill::HITS().get().id().unwrap()) {
                let mut new_stat: i32 = player.get_skills().get_level(Skill::HITS().get().id().unwrap()) + hp_restored;
                if new_stat > player.get_skills().get_max_stat(Skill::HITS().get().id().unwrap()) {
                    new_stat = player.get_skills().get_max_stat(Skill::HITS().get().id().unwrap());
                }
                player.get_skills().set_level_3(Skill::HITS().get().id().unwrap(), new_stat, send_update);
                if !send_update {
                    player.get_skills().send_update_all();
                }
            }
        })
    }
    pub fn handle_tasty_kebab<'a>(&'a self, player: &'a Player, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::thinkbubble(item);
            player.player_server_message(MessageType::QUEST, &cat!("You eat the ", item.get_def(&player.get_world()).get_name()));
            player.player_server_message(MessageType::QUEST, &s("It heals some health"));
            match DataConversions::random(0, 2) {
                0 => {
                    Functions::say_3(player, &null(), &arr!([s("Yummmmm!")])).await;
                }
                1 => {
                    Functions::say_3(player, &null(), &arr!([s("Oh, so nice!!!")])).await;
                }
                2 => {
                    Functions::say_3(player, &null(), &arr!([s("Lovely!")])).await;
                }
                _ => {}
            }
        })
    }
    pub fn eaten_by_parts(&self, player: &Player, item: &Item) -> bool {
        let eaten_by_parts: Array<i32> = arr!([ItemId::CAKE.id(), ItemId::PARTIAL_CAKE.id(), ItemId::CHOCOLATE_CAKE.id(), ItemId::PARTIAL_CHOCOLATE_CAKE.id(), ItemId::SLICE_OF_CAKE.id(), ItemId::ROCK_CAKE.id(), ItemId::APPLE_PIE.id(), ItemId::HALF_AN_APPLE_PIE.id(), ItemId::REDBERRY_PIE.id(), ItemId::HALF_A_REDBERRY_PIE.id(), ItemId::MEAT_PIE.id(), ItemId::HALF_A_MEAT_PIE.id(), ItemId::PUMPKIN_PIE.id(), ItemId::HALF_A_PUMPKIN_PIE.id(), ItemId::WHITE_PUMPKIN_PIE.id(), ItemId::HALF_A_WHITE_PUMPKIN_PIE.id(), ItemId::MEAT_PIZZA.id(), ItemId::HALF_MEAT_PIZZA.id(), ItemId::ANCHOVIE_PIZZA.id(), ItemId::HALF_ANCHOVIE_PIZZA.id(), ItemId::PINEAPPLE_PIZZA.id(), ItemId::HALF_PINEAPPLE_PIZZA.id()]);
        return DataConversions::in_array(&eaten_by_parts, item.get_catalog_id());
    }
    pub fn add_food_result(&self, player: &Player, id: i32) {
        if id == ItemId::MEAT_PIZZA.id() {
            player.get_carried_items().get_inventory().add(&Item::new(ItemId::HALF_MEAT_PIZZA.id()));
        } else if id == ItemId::ANCHOVIE_PIZZA.id() {
            player.get_carried_items().get_inventory().add(&Item::new(ItemId::HALF_ANCHOVIE_PIZZA.id()));
        } else if id == ItemId::PINEAPPLE_PIZZA.id() {
            player.get_carried_items().get_inventory().add(&Item::new(ItemId::HALF_PINEAPPLE_PIZZA.id()));
        } else if id == ItemId::CAKE.id() {
            player.get_carried_items().get_inventory().add(&Item::new(ItemId::PARTIAL_CAKE.id()));
        } else if id == ItemId::PARTIAL_CAKE.id() {
            player.get_carried_items().get_inventory().add(&Item::new(ItemId::SLICE_OF_CAKE.id()));
        } else if id == ItemId::CHOCOLATE_CAKE.id() {
            player.get_carried_items().get_inventory().add(&Item::new(ItemId::PARTIAL_CHOCOLATE_CAKE.id()));
        } else if id == ItemId::PARTIAL_CHOCOLATE_CAKE.id() {
            player.get_carried_items().get_inventory().add(&Item::new(ItemId::CHOCOLATE_SLICE.id()));
        } else if id == ItemId::APPLE_PIE.id() {
            player.get_carried_items().get_inventory().add(&Item::new(ItemId::HALF_AN_APPLE_PIE.id()));
        } else if id == ItemId::HALF_AN_APPLE_PIE.id() {
            player.get_carried_items().get_inventory().add(&Item::new(ItemId::PIE_DISH.id()));
        } else if id == ItemId::REDBERRY_PIE.id() {
            player.get_carried_items().get_inventory().add(&Item::new(ItemId::HALF_A_REDBERRY_PIE.id()));
        } else if id == ItemId::HALF_A_REDBERRY_PIE.id() {
            player.get_carried_items().get_inventory().add(&Item::new(ItemId::PIE_DISH.id()));
        } else if id == ItemId::MEAT_PIE.id() {
            player.get_carried_items().get_inventory().add(&Item::new(ItemId::HALF_A_MEAT_PIE.id()));
        } else if id == ItemId::HALF_A_MEAT_PIE.id() {
            player.get_carried_items().get_inventory().add(&Item::new(ItemId::PIE_DISH.id()));
        } else if id == ItemId::LILYS_PUMPKIN_PIE.id() {
            player.get_carried_items().get_inventory().add(&Item::new(ItemId::HALF_A_LILYS_PUMPKIN_PIE.id()));
        } else if id == ItemId::HALF_A_LILYS_PUMPKIN_PIE.id() {
            player.get_carried_items().get_inventory().add(&Item::new(ItemId::PIE_DISH.id()));
        } else if id == ItemId::PUMPKIN_PIE.id() {
            player.get_carried_items().get_inventory().add(&Item::new(ItemId::HALF_A_PUMPKIN_PIE.id()));
        } else if id == ItemId::HALF_A_PUMPKIN_PIE.id() {
            player.get_carried_items().get_inventory().add(&Item::new(ItemId::PIE_DISH.id()));
        } else if id == ItemId::WHITE_PUMPKIN_PIE.id() {
            player.get_carried_items().get_inventory().add(&Item::new(ItemId::HALF_A_WHITE_PUMPKIN_PIE.id()));
        } else if id == ItemId::HALF_A_WHITE_PUMPKIN_PIE.id() {
            player.get_carried_items().get_inventory().add(&Item::new(ItemId::PIE_DISH.id()));
        } else if id == ItemId::STEW.id() || id == ItemId::CURRY.id() || id == ItemId::SPECIAL_CURRY_UNUSED.id() || id == ItemId::SEAWEED_SOUP.id() {
            player.get_carried_items().get_inventory().add(&Item::new(ItemId::BOWL.id()));
        }
    }
    pub fn hits_cape_heal(&self, player: &Player) -> i32 {
        let skillcape_heal: i32 = SkillCapes::should_activate_int(player, ItemId::HITS_CAPE);
        match skillcape_heal {
            3 => {
                player.player_server_message(MessageType::QUEST, &s("@lre@Your Hits cape allows you to gain a lot more nourishment from the food"));
                return 6;
            }
            2 => {
                player.player_server_message(MessageType::QUEST, &s("@lre@Your Hits cape allows you to gain some more nourishment from the food"));
                return 4;
            }
            1 => {
                player.player_server_message(MessageType::QUEST, &s("@lre@Your Hits cape allows you to gain a little more nourishment from the food"));
                return 2;
            }
            _ => {
                return 0;
            }
        }
        unreachable!()
    }
}
