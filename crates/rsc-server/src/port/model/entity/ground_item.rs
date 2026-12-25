// Translated from com.openrsc.server.model.entity.GroundItem by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub GroundItem(GroundItemFields): Entity, "com.openrsc.server.model.entity.GroundItem" [] {
        amount: i32,
        noted: bool,
        loc: ItemLoc,
        owner_username_hash: i64,
        spawned_time: i64,
    }
    methods {
        ENTITY_IS_ON: fn(&Obj, i32, i32) -> bool = |this, x, y| GroundItem::of(this).is_on(x, y);
        ENTITY_REMOVE: fn(&Obj) = |this| GroundItem::of(this).remove();
        TO_STRING: fn(&Obj) -> Str = |this| GroundItem::of(this).to_string();
    }
}

impl GroundItem {
    pub fn new_6(world: &World, id: i32, x: i32, y: i32, amount: i32, owner: &Player) -> Self {
        let this = Self::create();
        this.init_6(world, id, x, y, amount, owner);
        this
    }
    pub fn init_6(&self, world: &World, id: i32, x: i32, y: i32, amount: i32, owner: &Player) {
        self.init_world_int_int_int_int_player_long(world, id, x, y, amount, owner, System::current_time_millis());
    }
    pub fn new_world_int_int_int_int_player_boolean(world: &World, id: i32, x: i32, y: i32, amount: i32, owner: &Player, noted: bool) -> Self {
        let this = Self::create();
        this.init_world_int_int_int_int_player_boolean(world, id, x, y, amount, owner, noted);
        this
    }
    pub fn init_world_int_int_int_int_player_boolean(&self, world: &World, id: i32, x: i32, y: i32, amount: i32, owner: &Player, noted: bool) {
        self.init_8(world, id, x, y, amount, owner, System::current_time_millis(), noted);
    }
    pub fn new_world_int_int_int_int_player_long(world: &World, id: i32, x: i32, y: i32, amount: i32, owner: &Player, spawn_time: i64) -> Self {
        let this = Self::create();
        this.init_world_int_int_int_int_player_long(world, id, x, y, amount, owner, spawn_time);
        this
    }
    pub fn init_world_int_int_int_int_player_long(&self, world: &World, id: i32, x: i32, y: i32, amount: i32, owner: &Player, spawn_time: i64) {
        self.init_8(world, id, x, y, amount, owner, spawn_time, false);
    }
    pub fn new_8(world: &World, id: i32, x: i32, y: i32, amount: i32, owner: &Player, spawn_time: i64, noted: bool) -> Self {
        let this = Self::create();
        this.init_8(world, id, x, y, amount, owner, spawn_time, noted);
        this
    }
    pub fn init_8(&self, world: &World, id: i32, x: i32, y: i32, amount: i32, owner: &Player, spawn_time: i64, noted: bool) {
        Entity::init(self, world, EntityEntityType::GROUND_ITEM);
        self.f().loc.set(null());
        self.set_id(id);
        self.set_noted(noted);
        self.set_amount(amount);
        self.f().owner_username_hash.set(if owner.is_null() { 0 } else { owner.get_username_hash() });
        self.f().spawned_time.set(spawn_time);
        self.try_set_location(&Point::location(x, y));
        if !owner.is_null() {
            if owner.get_iron_man() == IronmanMode::Transfer.id() {
                self.set_attribute(&s("isTransferIronmanItem"), &Object::from(true));
            }
        }
    }
    pub fn new(world: &World, loc: &ItemLoc) -> Self {
        let this = Self::create();
        this.init(world, loc);
        this
    }
    pub fn init(&self, world: &World, loc: &ItemLoc) {
        Entity::init(self, world, EntityEntityType::GROUND_ITEM);
        self.f().loc.set(null());
        self.f().loc.set(loc.clone());
        self.set_id(loc.f().id.get());
        self.set_amount(loc.f().amount.get());
        self.f().spawned_time.set(System::current_time_millis());
        self.try_set_location(&Point::location(loc.f().x.get(), loc.f().y.get()));
    }
    pub fn try_set_location(&self, point: &Point) {
        if 1289 <= ItemId::NOTHING.id() || self.get_id() <= 1289 {
            self.set_location(point);
        }
    }
    pub fn is_on(&self, x: i32, y: i32) -> bool {
        return x == self.get_x() && y == self.get_y();
    }
    pub fn belongs_to(&self, player: &Player) -> bool {
        if player.get_iron_man() != IronmanMode::None.id() {
            let killed_by_mob_owner: i64 = self.get_attribute_2(&s("killedByMob"), &Some(-1_i64)).unwrap();
            if killed_by_mob_owner != -1_i64 {
                return killed_by_mob_owner == player.get_username_hash();
            }
        }
        return player.get_username_hash() == self.f().owner_username_hash.get() || self.f().owner_username_hash.get() == 0;
    }
    pub fn remove(&self) {
        if 1289 <= ItemId::NOTHING.id() || self.get_id() <= 1289 {
            if !self.is_removed() && !self.f().loc.get().is_null() && self.f().loc.get().get_respawn_time() > 0 {
                self.get_world().get_server().get_game_event_handler().add(&GroundItemDelayedEvent1::new(self, &self.get_world(), &null(), (self.f().loc.get().get_respawn_time() * 1000) as i64, &s("Respawn Ground Item")));
            }
            Entity::entity_remove(self);
        }
    }
    pub fn is_invisible_to_player(&self, player: &Player) -> bool {
        if self.belongs_to(player) {
            return false;
        }
        if self.get_def().is_members_only() && !self.get_world().get_server().get_config().f().member_world.get() {
            return true;
        }
        if self.get_def().is_untradable() {
            return true;
        }
        if self.get_attribute_2(&s("killerHash"), &Some(-1_i64)).unwrap() == player.get_username_hash() {
            return false;
        }
        if self.get_id() > player.get_client_limitations().f().max_item_id.get() {
            return true;
        }
        if player.get_iron_man() != IronmanMode::None.id() && self.get_attribute_2(&s("killedByMob"), &Some(-1_i64)).unwrap() != -1 {
            return false;
        }
        return System::current_time_millis() - self.f().spawned_time.get() <= 64000;
    }
    pub fn to_string(&self) -> Str {
        return cat!("Item(", self.get_id(), ", ", self.f().amount.get(), ") location = ", self.get_location().to_string());
    }
    pub fn get_def(&self) -> ItemDefinition {
        return self.get_world().get_server().get_entity_handler().get_item_def(self.get_id());
    }
    pub fn get_loc(&self) -> ItemLoc {
        return self.f().loc.get();
    }
    pub fn get_owner_username_hash(&self) -> i64 {
        return self.f().owner_username_hash.get();
    }
    pub fn get_noted(&self) -> bool {
        return self.f().noted.get();
    }
    pub fn set_noted(&self, noted: bool) {
        self.f().noted.set(noted);
    }
    pub fn get_amount(&self) -> i32 {
        return self.f().amount.get();
    }
    pub fn set_amount(&self, amount: i32) {
        if !self.get_def().is_null() {
            if self.get_def().is_stackable() || self.get_noted() {
                self.f().amount.set(amount);
            } else {
                self.f().amount.set(1);
            }
        }
    }
}

class! {
    pub GroundItemDelayedEvent1(GroundItemDelayedEvent1Fields): DelayedEvent, "com.openrsc.server.model.entity.GroundItem$1" [] {
        outer: GroundItem,
    }
    methods {
        GAME_TICK_EVENT_RUN: fn(&Obj) = |this| GroundItemDelayedEvent1::of(this).run();
    }
}

impl GroundItemDelayedEvent1 {
    pub fn new(outer: &GroundItem, world: &World, owner: &Player, delay_ms: i64, descriptor: &Str) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.init(world, owner, delay_ms, descriptor);
        this
    }
    pub fn init(&self, world: &World, owner: &Player, delay_ms: i64, descriptor: &Str) {
        DelayedEvent::init(self, world, owner, delay_ms, descriptor);
    }
    pub fn run(&self) {
        self.get_world().register_item(&GroundItem::new(&self.get_world(), &self.f().outer.get().f().loc.get()));
        self.stop();
    }
}
