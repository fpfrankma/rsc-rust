// Translated from com.openrsc.server.net.rsc.handlers.ItemUseOnGroundItem by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub ItemUseOnGroundItem(ItemUseOnGroundItemFields): Obj, "com.openrsc.server.net.rsc.handlers.ItemUseOnGroundItem" [PayloadProcessor] {
    }
    methods {
        PAYLOAD_PROCESSOR_PROCESS_ABSTRACTSTRUCT_PLAYER: fn(&Obj, &AbstractStruct, &Player) = |this, payload, player| ItemUseOnGroundItem::of(this).process_abstractstruct_player(&payload.cast(), player);
    }
}

impl ItemUseOnGroundItem {
    pub fn process_abstractstruct_player(&self, payload: &ItemOnGroundItemStruct, player: &Player) {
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
        let location: Point = Point::location(payload.f().ground_item_coord.get().get_x(), payload.f().ground_item_coord.get().get_y());
        let mut ground_item_id: i32 = 0;
        let mut inventory_slot: i32 = 0;
        ground_item_id = payload.f().ground_item_id.get();
        inventory_slot = payload.f().slot_index.get();
        let my_item: Item = player.get_carried_items().get_inventory().get(inventory_slot);
        if my_item.is_null() {
            return;
        }
        let g_item: GroundItem = player.get_region().get_item(ground_item_id, &location, player);
        if g_item.is_null() {
            player.set_suspicious_player(true, &s("item use on ground item null item"));
            player.reset_path();
            return;
        }
        if my_item.get_item_status().get_noted() || g_item.get_noted() {
            player.message(&s("Nothing interesting happens"));
            return;
        }
        let firemaking: bool = my_item.get_catalog_id() == ItemId::TINDERBOX.id();
        player.set_walk_to_action(&ItemUseOnGroundItemWalkToPointAction1::new(self, ground_item_id, &g_item, &my_item, player, &g_item.get_location(), if firemaking { 0 } else { 1 }));
    }
}

class! {
    pub ItemUseOnGroundItemWalkToPointAction1(ItemUseOnGroundItemWalkToPointAction1Fields): WalkToPointAction, "com.openrsc.server.net.rsc.handlers.ItemUseOnGroundItem$1" [] {
        outer: ItemUseOnGroundItem,
        c_ground_item_id: i32,
        c_g_item: GroundItem,
        c_my_item: Item,
    }
    methods {
        WALK_TO_ACTION_EXECUTE_INTERNAL: fn(&Obj) = |this| ItemUseOnGroundItemWalkToPointAction1::of(this).execute_internal();
    }
}

impl ItemUseOnGroundItemWalkToPointAction1 {
    pub fn new(outer: &ItemUseOnGroundItem, c_ground_item_id: i32, c_g_item: &GroundItem, c_my_item: &Item, owner: &Player, action_location: &Point, radius: i32) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.f().c_ground_item_id.set(c_ground_item_id);
        this.f().c_g_item.set(c_g_item.clone());
        this.f().c_my_item.set(c_my_item.clone());
        this.init(owner, action_location, radius);
        this
    }
    pub fn init(&self, owner: &Player, action_location: &Point, radius: i32) {
        WalkToPointAction::init(self, owner, action_location, radius);
    }
    pub fn execute_internal(&self) {
        if self.get_player().is_busy() || self.get_player().is_ranging() || self.get_player().get_region().get_item(self.f().c_ground_item_id.get(), &self.get_location(), &self.get_player()).is_null() || !self.get_player().can_reach(&self.f().c_g_item.get()) {
            return;
        }
        if self.f().c_my_item.get().is_null() || self.f().c_g_item.get().is_null() {
            return;
        }
        if (self.f().c_my_item.get().get_def(&self.get_player().get_world()).is_members_only() || self.f().c_g_item.get().get_def().is_members_only()) && !self.get_player().get_config().f().member_world.get() {
            self.get_player().message(&self.get_player().f().member_message.get());
            return;
        }
        self.get_player().get_world().get_server().get_plugin_handler().handle_plugin_4(UseObjTrigger::CLASS, &self.get_player(), &arr!([self.get_player().obj(), self.f().c_g_item.get().obj(), self.f().c_my_item.get().obj()]), self);
    }
}
