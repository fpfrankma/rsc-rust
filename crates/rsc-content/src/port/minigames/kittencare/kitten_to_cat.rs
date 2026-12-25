// Translated from com.openrsc.server.plugins.authentic.minigames.kittencare.KittenToCat by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub KittenToCat(KittenToCatFields): Obj, "com.openrsc.server.plugins.authentic.minigames.kittencare.KittenToCat" [MiniGameInterface, CatGrowthTrigger, DropObjTrigger, OpInvTrigger, UseInvTrigger, UseNpcTrigger] {
    }
    methods {
        MINI_GAME_INTERFACE_GET_MINI_GAME_ID: fn(&Obj) -> i32 = |this| KittenToCat::of(this).get_mini_game_id();
        MINI_GAME_INTERFACE_GET_MINI_GAME_NAME: fn(&Obj) -> Str = |this| KittenToCat::of(this).get_mini_game_name();
        MINI_GAME_INTERFACE_IS_MEMBERS: fn(&Obj) -> bool = |this| KittenToCat::of(this).is_members();
        MINI_GAME_INTERFACE_HANDLE_REWARD: fn(&Obj, &Player) = |this, player| KittenToCat::of(this).handle_reward(player);
        DROP_OBJ_TRIGGER_BLOCK_DROP_OBJ: fn(&Obj, &Player, Option<i32>, &Item, Option<bool>) -> bool = |this, player, inv_index, item, from_inventory| KittenToCat::of(this).block_drop_obj(player, inv_index, item, from_inventory);
        DROP_OBJ_TRIGGER_ON_DROP_OBJ: for<'b> fn(&'b Obj, &'b Player, Option<i32>, &'b Item, Option<bool>) -> Later<'b, ()> = |this, player, inv_index, item, from_inventory| KittenToCat::of(this).on_drop_obj(player, inv_index, item, from_inventory);
        OP_INV_TRIGGER_BLOCK_OP_INV: fn(&Obj, &Player, Option<i32>, &Item, &Str) -> bool = |this, player, inv_index, item, command| KittenToCat::of(this).block_op_inv(player, inv_index, item, command);
        OP_INV_TRIGGER_ON_OP_INV: for<'b> fn(&'b Obj, &'b Player, Option<i32>, &'b Item, &'b Str) -> Later<'b, ()> = |this, player, inv_index, item, command| KittenToCat::of(this).on_op_inv(player, inv_index, item, command);
        CAT_GROWTH_TRIGGER_BLOCK_CAT_GROWTH: fn(&Obj, &Player) -> bool = |this, player| KittenToCat::of(this).block_cat_growth(player);
        CAT_GROWTH_TRIGGER_ON_CAT_GROWTH: for<'b> fn(&'b Obj, &'b Player) -> Later<'b, ()> = |this, player| KittenToCat::of(this).on_cat_growth(player);
        USE_INV_TRIGGER_BLOCK_USE_INV: fn(&Obj, &Player, Option<i32>, &Item, &Item) -> bool = |this, player, inv_index, item1, item2| KittenToCat::of(this).block_use_inv(player, inv_index, item1, item2);
        USE_INV_TRIGGER_ON_USE_INV: for<'b> fn(&'b Obj, &'b Player, Option<i32>, &'b Item, &'b Item) -> Later<'b, ()> = |this, player, inv_index, item1, item2| KittenToCat::of(this).on_use_inv(player, inv_index, item1, item2);
        USE_NPC_TRIGGER_BLOCK_USE_NPC: fn(&Obj, &Player, &Npc, &Item) -> bool = |this, player, n, item| KittenToCat::of(this).block_use_npc(player, n, item);
        USE_NPC_TRIGGER_ON_USE_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc, &'b Item) -> Later<'b, ()> = |this, player, n, item| KittenToCat::of(this).on_use_npc(player, n, item);
    }
}

impl KittenToCat {
    pub const BASE_FACTOR: i32 = 16;
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn get_mini_game_id(&self) -> i32 {
        return Minigames::KITTEN_CARE;
    }
    pub fn get_mini_game_name(&self) -> Str {
        return s("Kitten Care (members)");
    }
    pub fn is_members(&self) -> bool {
        return true;
    }
    pub fn handle_reward(&self, player: &Player) {
    }
    pub fn block_drop_obj(&self, player: &Player, inv_index: Option<i32>, item: &Item, from_inventory: Option<bool>) -> bool {
        return item.get_catalog_id() == ItemId::KITTEN.id();
    }
    pub fn on_drop_obj<'a>(&'a self, player: &'a Player, inv_index: Option<i32>, item: &'a Item, from_inventory: Option<bool>) -> Later<'a, ()> {
        Box::pin(async move {
            if item.get_catalog_id() == ItemId::KITTEN.id() {
                let mut total_released: i32 = 1;
                if player.get_cache().has_key(&s("kittens_released")) {
                    total_released += player.get_cache().get_int(&s("kittens_released"));
                }
                player.get_cache().set(&s("kittens_released"), total_released);
                player.get_carried_items().remove(&Item::new(ItemId::KITTEN.id()));
                Functions::mes(&arr!([s("you drop the kitten")]));
                Functions::delay_1(2).await;
                Functions::mes(&arr!([s("it's upset and runs away")]));
                Functions::delay().await;
            }
            let state: KittenState = KittenState::new();
            state.save_state(player);
        })
    }
    pub fn block_op_inv(&self, player: &Player, inv_index: Option<i32>, item: &Item, command: &Str) -> bool {
        return item.get_catalog_id() == ItemId::KITTEN.id();
    }
    pub fn on_op_inv<'a>(&'a self, player: &'a Player, inv_index: Option<i32>, item: &'a Item, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if item.get_catalog_id() == ItemId::KITTEN.id() {
                Functions::mes(&arr!([s("you softly stroke the kitten")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("@yel@kitten:..purr..purr..")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("the kitten appreciates the attention")]));
                Functions::delay().await;
                self.reduce_kittens_loneliness(player);
            } else {
            }
        })
    }
    pub fn entertain_cat<'a>(&'a self, item: &'a Item, player: &'a Player, is_grown: bool) -> Later<'a, ()> {
        Box::pin(async move {
            if item.get_catalog_id() == ItemId::BALL_OF_WOOL.id() {
                if !is_grown {
                    Functions::mes(&arr!([s("your kitten plays around with the ball of wool")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("it seems to love pouncing on it")]));
                    Functions::delay_1(3).await;
                    self.reduce_kittens_loneliness(player);
                } else {
                    Functions::mes(&arr!([s("your cat plays around with the ball of wool")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("it seems to love pouncing on it")]));
                    Functions::delay_1(3).await;
                }
            } else if item.get_catalog_id() == ItemId::WOOL.id() {
                if !is_grown {
                    Functions::mes(&arr!([s("your kitten plays around with the wool")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("it seems to be enjoying itself")]));
                    Functions::delay_1(3).await;
                    self.reduce_kittens_loneliness(player);
                } else {
                    Functions::mes(&arr!([s("your cat plays around with the wool")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("it seems to be enjoying itself")]));
                    Functions::delay_1(3).await;
                }
            }
        })
    }
    pub fn feed_cat<'a>(&'a self, item: &'a Item, player: &'a Player, is_grown: bool) -> Later<'a, ()> {
        Box::pin(async move {
            let mut feeded: bool = false;
            match ItemId::get_by_id(Some(item.get_catalog_id())).checked() {
                ItemId::MILK => {
                    player.get_carried_items().remove(&Item::new(item.get_catalog_id()));
                    player.get_carried_items().get_inventory().add(&Item::new(ItemId::BUCKET.id()));
                    if !is_grown {
                        Functions::mes(&arr!([s("you give the kitten the milk")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("the kitten quickly laps it up then licks his paws")]));
                        Functions::delay_1(3).await;
                    } else {
                        Functions::mes(&arr!([s("you give the cat the milk")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("the kitten quickly laps it up then licks his paws")]));
                        Functions::delay_1(3).await;
                    }
                    feeded = true;
                }
                ItemId::RAW_SHRIMP | ItemId::RAW_SARDINE | ItemId::SEASONED_SARDINE | ItemId::SARDINE | ItemId::RAW_ANCHOVIES | ItemId::RAW_TROUT | ItemId::TROUT | ItemId::RAW_SALMON | ItemId::SALMON | ItemId::RAW_TUNA | ItemId::TUNA => {
                    player.get_carried_items().remove(&Item::new(item.get_catalog_id()));
                    if !is_grown {
                        Functions::mes(&arr!([cat!("you give the kitten the ", item.get_def(&player.get_world()).get_name()), s("the kitten quickly eats it up then licks his paws")]));
                    } else {
                        Functions::mes(&arr!([cat!("you give the cat the ", item.get_def(&player.get_world()).get_name()), s("it quickly eat's them up and licks its paws")]));
                    }
                    feeded = true;
                }
                _ => {
                }
            }
            if feeded && !is_grown {
                self.reduce_kittens_hunger(player);
            }
        })
    }
    pub fn reduce_kittens_loneliness(&self, player: &Player) {
        let state: KittenState = KittenState::new();
        state.load_state(player);
        let loneliness: i32 = state.get_loneliness();
        if loneliness >= KittenToCat::BASE_FACTOR {
            state.set_loneliness(loneliness - KittenToCat::BASE_FACTOR);
            state.save_state(player);
        }
    }
    pub fn reduce_kittens_hunger(&self, player: &Player) {
        let state: KittenState = KittenState::new();
        state.load_state(player);
        let hunger: i32 = state.get_hunger();
        if hunger >= KittenToCat::BASE_FACTOR {
            state.set_hunger(hunger - KittenToCat::BASE_FACTOR);
            state.save_state(player);
        }
    }
    pub fn block_cat_growth(&self, player: &Player) -> bool {
        return player.get_carried_items().has_catalog_id(ItemId::KITTEN.id());
    }
    pub fn on_cat_growth<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            if player.get_carried_items().has_catalog_id(ItemId::KITTEN.id()) {
                let state: KittenState = KittenState::new();
                state.load_state(player);
                let mut kitten_hunger: i32 = state.get_hunger();
                let mut kitten_loneliness: i32 = state.get_loneliness();
                let mut kitten_events: i32 = state.get_events();
                let change_hunger: i32 = DataConversions::random(4, 6);
                let change_loneliness: i32 = DataConversions::random(4, 6);
                let t_hunger: bool = (kitten_hunger + change_hunger) / KittenToCat::BASE_FACTOR - kitten_hunger / KittenToCat::BASE_FACTOR > 0;
                let t_loneliness: bool = (kitten_loneliness + change_loneliness) / KittenToCat::BASE_FACTOR - kitten_loneliness / KittenToCat::BASE_FACTOR > 0;
                kitten_hunger += change_hunger;
                kitten_loneliness += change_loneliness;
                let mut messages: List<Str> = List::<Str>::new();
                if t_hunger && t_loneliness {
                    messages = KittenMessageSolver::messages_combined(kitten_hunger, kitten_loneliness);
                    kitten_events += 1;
                } else if t_hunger {
                    messages = KittenMessageSolver::messages_hunger(kitten_hunger);
                    kitten_events += 1;
                } else if t_loneliness {
                    messages = KittenMessageSolver::messages_loneliness(kitten_loneliness);
                    kitten_events += 1;
                }
                for message in messages.each() {
                    player.message(&message);
                }
                if kitten_hunger >= 4 * KittenToCat::BASE_FACTOR || kitten_loneliness >= 4 * KittenToCat::BASE_FACTOR {
                    let mut total_released: i32 = 1;
                    if player.get_cache().has_key(&s("kittens_released")) {
                        total_released += player.get_cache().get_int(&s("kittens_released"));
                    }
                    player.get_cache().set(&s("kittens_released"), total_released);
                    player.get_carried_items().remove(&Item::new(ItemId::KITTEN.id()));
                    kitten_events = { let given: i32 = { let given: i32 = 0; kitten_loneliness = given.clone(); given }; kitten_hunger = given.clone(); given };
                } else if kitten_events >= 32 {
                    let mut total_raised: i32 = 1;
                    if player.get_cache().has_key(&s("kittens_raised")) {
                        total_raised += player.get_cache().get_int(&s("kittens_raised"));
                    }
                    player.get_carried_items().remove(&Item::new(ItemId::KITTEN.id()));
                    player.get_carried_items().get_inventory().add(&Item::new(ItemId::CAT.id()));
                    player.get_cache().set(&s("kittens_raised"), total_raised);
                    kitten_events = { let given: i32 = { let given: i32 = 0; kitten_loneliness = given.clone(); given }; kitten_hunger = given.clone(); given };
                    Functions::mes(&arr!([s("you're kitten has grown into a healthy cat")]));
                    Functions::delay_1(2).await;
                    Functions::mes(&arr!([s("it can hunt for its self now")]));
                    Functions::delay_1(2).await;
                }
                state.set_events(kitten_events);
                state.set_hunger(kitten_hunger);
                state.set_loneliness(kitten_loneliness);
                state.save_state(player);
            }
        })
    }
    pub fn block_use_inv(&self, player: &Player, inv_index: Option<i32>, item1: &Item, item2: &Item) -> bool {
        return self.is_food_on_cat(item1, item2) || self.is_entertainment_for_cat(item1, item2);
    }
    pub fn on_use_inv<'a>(&'a self, player: &'a Player, inv_index: Option<i32>, item1: &'a Item, item2: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if self.is_food_on_cat(item1, item2) || self.is_entertainment_for_cat(item1, item2) {
                let is_grown_cat: bool = item1.get_catalog_id() != ItemId::KITTEN.id() && item2.get_catalog_id() != ItemId::KITTEN.id();
                let mut item: Item = null();
                if is_grown_cat {
                    item = if item1.get_catalog_id() == ItemId::CAT.id() { item2.clone() } else { item1.clone() };
                } else {
                    item = if item1.get_catalog_id() == ItemId::KITTEN.id() { item2.clone() } else { item1.clone() };
                }
                if self.is_entertainment_for_cat(item1, item2) {
                    self.entertain_cat(&item, player, is_grown_cat).await;
                } else if self.is_food_on_cat(item1, item2) {
                    self.feed_cat(&item, player, is_grown_cat).await;
                }
            }
        })
    }
    pub fn is_entertainment_for_cat(&self, item1: &Item, item2: &Item) -> bool {
        return Functions::compare_items_ids(item1, item2, ItemId::KITTEN.id(), ItemId::BALL_OF_WOOL.id()) || Functions::compare_items_ids(item1, item2, ItemId::CAT.id(), ItemId::BALL_OF_WOOL.id()) || Functions::compare_items_ids(item1, item2, ItemId::KITTEN.id(), ItemId::WOOL.id()) || Functions::compare_items_ids(item1, item2, ItemId::CAT.id(), ItemId::WOOL.id());
    }
    pub fn is_food_on_cat(&self, item1: &Item, item2: &Item) -> bool {
        return (item2.get_catalog_id() == ItemId::KITTEN.id() || item2.get_catalog_id() == ItemId::CAT.id()) && Functions::in_array_object_objects(&item1.get_catalog_id().obj(), &arr!([ItemId::MILK.id().obj(), ItemId::RAW_SHRIMP.id().obj(), ItemId::RAW_SARDINE.id().obj(), ItemId::SEASONED_SARDINE.id().obj(), ItemId::SARDINE.id().obj(), ItemId::RAW_ANCHOVIES.id().obj(), ItemId::RAW_TROUT.id().obj(), ItemId::TROUT.id().obj(), ItemId::RAW_SALMON.id().obj(), ItemId::SALMON.id().obj(), ItemId::RAW_TUNA.id().obj(), ItemId::TUNA.id().obj()])) || (item1.get_catalog_id() == ItemId::KITTEN.id() || item1.get_catalog_id() == ItemId::CAT.id()) && Functions::in_array_object_objects(&item2.get_catalog_id().obj(), &arr!([ItemId::MILK.id().obj(), ItemId::RAW_SHRIMP.id().obj(), ItemId::RAW_SARDINE.id().obj(), ItemId::SEASONED_SARDINE.id().obj(), ItemId::SARDINE.id().obj(), ItemId::RAW_ANCHOVIES.id().obj(), ItemId::RAW_TROUT.id().obj(), ItemId::TROUT.id().obj(), ItemId::RAW_SALMON.id().obj(), ItemId::SALMON.id().obj(), ItemId::RAW_TUNA.id().obj(), ItemId::TUNA.id().obj()]));
    }
    pub fn block_use_npc(&self, player: &Player, n: &Npc, item: &Item) -> bool {
        return (item.get_catalog_id() == ItemId::KITTEN.id() || item.get_catalog_id() == ItemId::CAT.id()) && n.get_id() == NpcId::RAT_WITCHES_POTION.id();
    }
    pub fn on_use_npc<'a>(&'a self, player: &'a Player, n: &'a Npc, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if item.get_catalog_id() == ItemId::KITTEN.id() && n.get_id() == NpcId::RAT_WITCHES_POTION.id() {
                player.message(&s("it pounces on the rat..."));
                if DataConversions::random(0, 9) == 0 {
                    n.face(player);
                    Functions::delay().await;
                    n.remove();
                    Functions::delay_1(2).await;
                    Functions::mes(&arr!([s("...and quickly gobbles it up")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("it returns to your satchel licking it's paws")]));
                    Functions::delay_1(3).await;
                    self.reduce_kittens_loneliness(player);
                }
            } else if item.get_catalog_id() == ItemId::CAT.id() && n.get_id() == NpcId::RAT_WITCHES_POTION.id() {
                player.message(&s("the cat pounces on the rat..."));
                n.face(player);
                Functions::delay().await;
                n.remove();
                Functions::delay_1(2).await;
                Functions::mes(&arr!([s("...and quickly gobbles it up")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("it returns to your satchel licking it's paws")]));
                Functions::delay_1(3).await;
            }
        })
    }
}
