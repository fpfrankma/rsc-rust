// Translated from com.openrsc.server.plugins.authentic.skills.firemaking.Firemaking by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Firemaking(FiremakingFields): Obj, "com.openrsc.server.plugins.authentic.skills.firemaking.Firemaking" [UseObjTrigger, UseInvTrigger] {
    }
    methods {
        USE_OBJ_TRIGGER_BLOCK_USE_OBJ: fn(&Obj, &Player, &GroundItem, &Item) -> bool = |this, player, item, my_item| Firemaking::of(this).block_use_obj(player, item, my_item);
        USE_OBJ_TRIGGER_ON_USE_OBJ: for<'b> fn(&'b Obj, &'b Player, &'b GroundItem, &'b Item) -> Later<'b, ()> = |this, player, item, my_item| Firemaking::of(this).on_use_obj(player, item, my_item);
        USE_INV_TRIGGER_BLOCK_USE_INV: fn(&Obj, &Player, Option<i32>, &Item, &Item) -> bool = |this, player, inv_index, item1, item2| Firemaking::of(this).block_use_inv(player, inv_index, item1, item2);
        USE_INV_TRIGGER_ON_USE_INV: for<'b> fn(&'b Obj, &'b Player, Option<i32>, &'b Item, &'b Item) -> Later<'b, ()> = |this, player, inv_index, item1, item2| Firemaking::of(this).on_use_inv(player, inv_index, item1, item2);
    }
}

impl Firemaking {
    #[allow(non_snake_case)]
    pub fn TINDERBOX() -> &'static Field<i32> {
        static_field!(i32 = ItemId::TINDERBOX.id())
    }
    #[allow(non_snake_case)]
    pub fn LOGS() -> &'static Field<Array<i32>> {
        static_field!(Array<i32> = arr!([ItemId::LOGS.id(), ItemId::OAK_LOGS.id(), ItemId::WILLOW_LOGS.id(), ItemId::MAPLE_LOGS.id(), ItemId::YEW_LOGS.id(), ItemId::MAGIC_LOGS.id()]))
    }
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_use_obj(&self, player: &Player, item: &GroundItem, my_item: &Item) -> bool {
        return my_item.get_catalog_id() == Firemaking::TINDERBOX().get() && Functions::in_array(item.get_id(), &Firemaking::LOGS().get());
    }
    pub fn on_use_obj<'a>(&'a self, player: &'a Player, item: &'a GroundItem, my_item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if item.get_id() == ItemId::LOGS.id() {
                self.handle_firemaking(item, player).await;
            } else {
                player.message(&s("Nothing interesting happens"));
            }
        })
    }
    pub fn handle_firemaking<'a>(&'a self, g_item: &'a GroundItem, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            let def: FiremakingDef = player.get_world().get_server().get_entity_handler().get_firemaking_def(g_item.get_id());
            if def.is_null() {
                player.message(&s("Nothing interesting happens."));
                return;
            }
            if !player.get_view_area().get_game_object(&g_item.get_location()).is_null() {
                player.player_server_message(MessageType::QUEST, &s("You can't light a fire here"));
                return;
            }
            let mut repeat: i32 = 1;
            Functions::startbatch(repeat);
            self.batch_firemaking(player, g_item, &def).await;
        })
    }
    pub fn batch_firemaking<'a>(&'a self, player: &'a Player, g_item: &'a GroundItem, def: &'a FiremakingDef) -> Later<'a, ()> {
        Box::pin(async move {
            let mut g_item = g_item.clone();
            Functions::thinkbubble(&Item::new(Firemaking::TINDERBOX().get()));
            player.player_server_message(MessageType::QUEST, &s("You attempt to light the logs"));
            Functions::delay_1(3).await;
            if Formulae::light_logs(player.get_skills().get_level(Skill::FIREMAKING().get().id().unwrap())) {
                if !g_item.is_removed() {
                    player.player_server_message(MessageType::QUEST, &s("The fire catches and the logs begin to burn"));
                    let duration: i32 = if SkillCapes::should_activate(player, ItemId::FIREMAKING_CAPE) { def.get_length() * 2 } else { def.get_length() };
                    player.get_world().unregister_item(&g_item);
                    let fire: GameObject = GameObject::new_5(&player.get_world(), &g_item.get_location(), 97, 0, 0);
                    player.get_world().register_game_object(&fire);
                    player.get_world().get_server().get_game_event_handler().add(&FiremakingSingleEvent1::new(self, &fire, &player.get_world(), &null(), duration, &s("Light Logs Fire Removal")));
                    player.inc_exp(Skill::FIREMAKING().get().id().unwrap(), Firemaking::get_exp(player.get_skills().get_max_stat(Skill::FIREMAKING().get().id().unwrap()), 25), true);
                }
                Functions::updatebatchlocation(&player.get_location());
                Functions::updatebatch();
                if !Functions::ifinterrupted() && !Functions::isbatchcomplete() {
                    let log: Item = player.get_carried_items().get_inventory().get(player.get_carried_items().get_inventory().get_last_index_by_id_2(g_item.get_id(), &Optional::of(&Some(false))));
                    if log.is_null() {
                        return;
                    }
                    player.get_carried_items().remove(&log);
                    g_item = GroundItem::new_6(&player.get_world(), log.get_catalog_id(), player.get_x(), player.get_y(), 1, player);
                    player.get_world().register_item(&g_item);
                    if !player.get_view_area().get_game_object(&g_item.get_location()).is_null() {
                        player.player_server_message(MessageType::QUEST, &s("You can't light a fire here"));
                        return;
                    }
                    self.batch_firemaking(player, &g_item, def).await;
                }
            } else {
                player.player_server_message(MessageType::QUEST, &s("You fail to light a fire"));
                Functions::updatebatchlocation(&player.get_location());
                Functions::updatebatch();
                if !Functions::ifinterrupted() && !Functions::isbatchcomplete() {
                    Functions::delay_1(2).await;
                    self.batch_firemaking(player, &g_item, def).await;
                }
            }
        })
    }
    pub fn handle_custom_firemaking<'a>(&'a self, g_item: &'a GroundItem, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            let def: FiremakingDef = player.get_world().get_server().get_entity_handler().get_firemaking_def(g_item.get_id());
            if def.is_null() {
                player.message(&s("Nothing interesting happens"));
                return;
            }
            if player.get_skills().get_level(Skill::FIREMAKING().get().id().unwrap()) < def.get_required_level() {
                player.message(&cat!("You need at least ", def.get_required_level(), " firemaking to light these logs"));
                return;
            }
            if !player.get_view_area().get_game_object(&g_item.get_location()).is_null() {
                player.player_server_message(MessageType::QUEST, &s("You can't light a fire here"));
                return;
            }
            let mut repeat: i32 = 1;
            Functions::startbatch(repeat);
            self.batch_custom_firemaking(player, g_item, &def).await;
        })
    }
    pub fn batch_custom_firemaking<'a>(&'a self, player: &'a Player, g_item: &'a GroundItem, def: &'a FiremakingDef) -> Later<'a, ()> {
        Box::pin(async move {
            let mut g_item = g_item.clone();
            Functions::thinkbubble(&Item::new(Firemaking::TINDERBOX().get()));
            player.player_server_message(MessageType::QUEST, &s("You attempt to light the logs"));
            Functions::delay_1(3).await;
            if Formulae::light_custom_logs(def, player.get_skills().get_level(Skill::FIREMAKING().get().id().unwrap())) {
                if !g_item.is_removed() {
                    player.player_server_message(MessageType::QUEST, &s("The fire catches and the logs begin to burn"));
                    player.get_world().unregister_item(&g_item);
                    let fire: GameObject = GameObject::new_5(&player.get_world(), &g_item.get_location(), 97, 0, 0);
                    player.get_world().register_game_object(&fire);
                    let duration: i32 = if SkillCapes::should_activate(player, ItemId::FIREMAKING_CAPE) { 330 * 1000 } else { def.get_length() };
                    player.get_world().get_server().get_game_event_handler().add(&FiremakingSingleEvent2::new(self, &fire, player, &player.get_world(), &null(), duration, &s("Firemaking Logs Lit")));
                    player.inc_exp(Skill::FIREMAKING().get().id().unwrap(), def.get_exp(), true);
                }
                Functions::updatebatchlocation(&player.get_location());
                Functions::updatebatch();
                if !Functions::ifinterrupted() && !Functions::isbatchcomplete() {
                    let log: Item = player.get_carried_items().get_inventory().get(player.get_carried_items().get_inventory().get_last_index_by_id_2(g_item.get_id(), &Optional::of(&Some(false))));
                    if log.is_null() {
                        return;
                    }
                    Functions::delay().await;
                    player.get_carried_items().remove(&log);
                    g_item = GroundItem::new_6(&player.get_world(), log.get_catalog_id(), player.get_x(), player.get_y(), 1, player);
                    player.get_world().register_item(&g_item);
                    Functions::delay_1(2).await;
                    if !player.get_view_area().get_game_object(&g_item.get_location()).is_null() {
                        player.player_server_message(MessageType::QUEST, &s("You can't light a fire here"));
                        return;
                    }
                    self.batch_custom_firemaking(player, &g_item, def).await;
                }
            } else {
                player.player_server_message(MessageType::QUEST, &s("You fail to light a fire"));
                Functions::updatebatchlocation(&player.get_location());
                Functions::updatebatch();
                if !Functions::ifinterrupted() && !Functions::isbatchcomplete() {
                    Functions::delay_1(2).await;
                    self.batch_custom_firemaking(player, &g_item, def).await;
                }
            }
        })
    }
    pub fn firemaking_walk(&self, player: &Player) {
        let x_pos: i32 = player.get_x();
        let y_pos: i32 = player.get_y();
        let tile: TileValue = player.get_world().get_tile_2(x_pos, y_pos);
        let mut tile_near: TileValue = null();
        if (tile.f().traversal_mask.get() as i32) & CollisionFlag::WEST_BLOCKED == 0 {
            tile_near = player.get_world().get_tile_2(x_pos + 1, y_pos);
            if !tile_near.is_null() && (tile_near.f().traversal_mask.get() as i32) & CollisionFlag::FULL_BLOCK == 0 && player.get_view_area().get_game_object(&Point::new(x_pos + 1, y_pos)).is_null() {
                player.walk(player.get_x() + 1, player.get_y());
                return;
            }
        }
        if (tile.f().traversal_mask.get() as i32) & CollisionFlag::EAST_BLOCKED == 0 {
            tile_near = player.get_world().get_tile_2(x_pos - 1, y_pos);
            if !tile_near.is_null() && (tile_near.f().traversal_mask.get() as i32) & CollisionFlag::FULL_BLOCK == 0 && player.get_view_area().get_game_object(&Point::new(x_pos - 1, y_pos)).is_null() {
                player.walk(player.get_x() - 1, player.get_y());
                return;
            }
        }
        if (tile.f().traversal_mask.get() as i32) & CollisionFlag::NORTH_BLOCKED == 0 {
            tile_near = player.get_world().get_tile_2(x_pos, y_pos - 1);
            if !tile_near.is_null() && (tile_near.f().traversal_mask.get() as i32) & CollisionFlag::FULL_BLOCK == 0 && player.get_view_area().get_game_object(&Point::new(x_pos, y_pos - 1)).is_null() {
                player.walk(player.get_x(), player.get_y() - 1);
                return;
            }
        }
        if (tile.f().traversal_mask.get() as i32) & CollisionFlag::SOUTH_BLOCKED == 0 {
            tile_near = player.get_world().get_tile_2(x_pos, y_pos + 1);
            if !tile_near.is_null() && (tile_near.f().traversal_mask.get() as i32) & CollisionFlag::FULL_BLOCK == 0 && player.get_view_area().get_game_object(&Point::new(x_pos, y_pos + 1)).is_null() {
                player.walk(player.get_x(), player.get_y() + 1);
                return;
            }
        }
    }
    pub fn block_use_inv(&self, player: &Player, inv_index: Option<i32>, item1: &Item, item2: &Item) -> bool {
        return Functions::compare_items_ids(item1, item2, Firemaking::TINDERBOX().get(), ItemId::LOGS.id());
    }
    pub fn on_use_inv<'a>(&'a self, player: &'a Player, inv_index: Option<i32>, item1: &'a Item, item2: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if item1.get_catalog_id() == Firemaking::TINDERBOX().get() && Functions::in_array(item2.get_catalog_id(), &Firemaking::LOGS().get()) || item2.get_catalog_id() == Firemaking::TINDERBOX().get() && Functions::in_array(item1.get_catalog_id(), &Firemaking::LOGS().get()) {
                player.player_server_message(MessageType::QUEST, &s("I think you should put the logs down before you light them!"));
            }
        })
    }
    pub fn get_exp(level: i32, base_exp: i32) -> i32 {
        return (((base_exp as f64) + (level as f64) * 1.75) * 4.0) as i32;
    }
}

class! {
    pub FiremakingSingleEvent1(FiremakingSingleEvent1Fields): SingleEvent, "com.openrsc.server.plugins.authentic.skills.firemaking.Firemaking$1" [] {
        outer: Firemaking,
        c_fire: GameObject,
    }
    methods {
        SINGLE_EVENT_ACTION: fn(&Obj) = |this| FiremakingSingleEvent1::of(this).action();
    }
}

impl FiremakingSingleEvent1 {
    pub fn new(outer: &Firemaking, c_fire: &GameObject, world: &World, owner: &Player, delay: i32, descriptor: &Str) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.f().c_fire.set(c_fire.clone());
        this.init(world, owner, delay, descriptor);
        this
    }
    pub fn init(&self, world: &World, owner: &Player, delay: i32, descriptor: &Str) {
        SingleEvent::init(self, world, owner, delay, descriptor);
    }
    pub fn action(&self) {
        self.get_world().register_item(&GroundItem::new_6(&self.get_world(), ItemId::ASHES.id(), self.f().c_fire.get().get_x(), self.f().c_fire.get().get_y(), 1, &null::<Player>()));
        self.get_world().unregister_game_object(&self.f().c_fire.get());
    }
}

class! {
    pub FiremakingSingleEvent2(FiremakingSingleEvent2Fields): SingleEvent, "com.openrsc.server.plugins.authentic.skills.firemaking.Firemaking$2" [] {
        outer: Firemaking,
        c_fire: GameObject,
        c_player: Player,
    }
    methods {
        SINGLE_EVENT_ACTION: fn(&Obj) = |this| FiremakingSingleEvent2::of(this).action();
    }
}

impl FiremakingSingleEvent2 {
    pub fn new(outer: &Firemaking, c_fire: &GameObject, c_player: &Player, world: &World, owner: &Player, delay: i32, descriptor: &Str) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.f().c_fire.set(c_fire.clone());
        this.f().c_player.set(c_player.clone());
        this.init(world, owner, delay, descriptor);
        this
    }
    pub fn init(&self, world: &World, owner: &Player, delay: i32, descriptor: &Str) {
        SingleEvent::init(self, world, owner, delay, descriptor);
    }
    pub fn action(&self) {
        if !self.f().c_fire.get().is_null() {
            self.get_world().register_item(&GroundItem::new_6(&self.f().c_player.get().get_world(), ItemId::ASHES.id(), self.f().c_fire.get().get_x(), self.f().c_fire.get().get_y(), 1, &null::<Player>()));
            self.get_world().unregister_game_object(&self.f().c_fire.get());
        }
    }
}
