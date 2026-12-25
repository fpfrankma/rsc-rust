// Translated from com.openrsc.server.net.rsc.handlers.GroundItemTake by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub GroundItemTake(GroundItemTakeFields): Obj, "com.openrsc.server.net.rsc.handlers.GroundItemTake" [PayloadProcessor] {
    }
    methods {
        PAYLOAD_PROCESSOR_PROCESS_ABSTRACTSTRUCT_PLAYER: fn(&Obj, &AbstractStruct, &Player) = |this, payload, player| GroundItemTake::of(this).process_abstractstruct_player(&payload.cast(), player);
    }
}

impl GroundItemTake {
    pub fn process_abstractstruct_player(&self, payload: &TargetPositionStruct, player: &Player) {
        if player.in_combat() {
            player.message(&s("You can't do that whilst you are fighting"));
            return;
        }
        if player.get_duel().is_dueling() {
            return;
        }
        if player.is_busy() {
            player.reset_path();
            return;
        }
        player.reset_all();
        let x: i32 = payload.f().coordinate.get().get_x();
        let y: i32 = payload.f().coordinate.get().get_y();
        if x < 0 || y < 0 {
            return;
        }
        let location: Point = Point::location(x, y);
        let item_id: i32 = payload.f().item_id.get();
        if item_id < 0 || item_id >= player.get_world().get_server().get_entity_handler().get_item_count() {
            return;
        }
        let item: GroundItem = player.get_view_area().get_visible_ground_item(item_id, &location, player);
        if item.is_null() {
            player.reset_path();
            return;
        }
        let mut distance: i32 = if !item.get_region().get_game_object_2(&location, player).is_null() { 1 } else { 0 };
        let on_tile: Player = item.get_region().get_player(location.get_x(), location.get_y(), player, true);
        if !on_tile.is_null() && on_tile.in_combat() {
            distance = 1;
        }
        if PathValidation::is_mob_blocking(player, location.get_x(), location.get_y()) {
            distance = 1;
        }
        player.set_walk_to_action(&GroundItemTakeWalkToPointAction1::new(self, &item, item_id, player, &item.get_location(), distance));
    }
}

class! {
    pub GroundItemTakeWalkToPointAction1(GroundItemTakeWalkToPointAction1Fields): WalkToPointAction, "com.openrsc.server.net.rsc.handlers.GroundItemTake$1" [] {
        outer: GroundItemTake,
        c_item: GroundItem,
        c_item_id: i32,
    }
    methods {
        WALK_TO_ACTION_EXECUTE_INTERNAL: fn(&Obj) = |this| GroundItemTakeWalkToPointAction1::of(this).execute_internal();
    }
}

impl GroundItemTakeWalkToPointAction1 {
    pub fn new(outer: &GroundItemTake, c_item: &GroundItem, c_item_id: i32, owner: &Player, action_location: &Point, radius: i32) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.f().c_item.set(c_item.clone());
        this.f().c_item_id.set(c_item_id);
        this.init(owner, action_location, radius);
        this
    }
    pub fn init(&self, owner: &Player, action_location: &Point, radius: i32) {
        WalkToPointAction::init(self, owner, action_location, radius);
    }
    pub fn execute_internal(&self) {
        if self.f().c_item.get().is_invisible_to_player(&self.get_player()) {
            return;
        }
        if self.get_player().is_busy() || self.get_player().is_ranging() || self.f().c_item.get().is_null() || self.f().c_item.get().is_removed() || self.get_player().get_region().get_item(self.f().c_item_id.get(), &self.get_location(), &self.get_player()).is_null() || !self.get_player().can_reach(&self.f().c_item.get()) || self.f().c_item.get().get_amount() < 1 {
            return;
        }
        if !self.f().c_item.get().belongs_to(&self.get_player()) && self.f().c_item.get().get_attribute_2(&s("isTransferIronmanItem"), &Some(false)).unwrap() {
            self.get_player().message(&s("That belongs to a Transfer Ironman player."));
            return;
        }
        if CertUtil::is_cert(self.f().c_item.get().get_id()) && self.get_player().get_cert_opt_out() && self.f().c_item.get().get_owner_username_hash() != 0 && !self.f().c_item.get().belongs_to(&self.get_player()) {
            self.get_player().message(&s("You have opted out of taking certs that other players have dropped."));
            return;
        }
        self.get_player().reset_all();
        self.get_player().get_world().get_server().get_plugin_handler().handle_plugin_4(TakeObjTrigger::CLASS, &self.get_player(), &arr!([self.get_player().obj(), self.f().c_item.get().obj()]), self);
    }
}
