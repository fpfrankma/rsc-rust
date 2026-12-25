// Translated from com.openrsc.server.net.rsc.handlers.ItemUseOnObject by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub ItemUseOnObject(ItemUseOnObjectFields): Obj, "com.openrsc.server.net.rsc.handlers.ItemUseOnObject" [PayloadProcessor] {
    }
    methods {
        PAYLOAD_PROCESSOR_PROCESS_ABSTRACTSTRUCT_PLAYER: fn(&Obj, &AbstractStruct, &Player) = |this, payload, player| ItemUseOnObject::of(this).process_abstractstruct_player(&payload.cast(), player);
    }
}

impl ItemUseOnObject {
    pub fn handle_door(&self, player: &Player, location: &Point, object: &GameObject, dir: i32, item: &Item) {
        player.set_walk_to_action(&ItemUseOnObjectWalkToObjectAction1::new(self, object, item, player, object));
    }
    pub fn handle_object(&self, player: &Player, location: &Point, object: &GameObject, item: &Item) {
        if (object.get_id() == 226 || object.get_id() == 232) && player.within_range_gameobject_int(object, 2) {
            player.reset_path();
            player.reset_all();
            if player.get_world().get_server().get_plugin_handler().up::<IPluginHandler>().handle_plugin_3(UseLocTrigger::CLASS, player, &arr!([player.obj(), object.obj(), item.obj()])) {
                return;
            }
        }
        player.set_walk_to_action(&ItemUseOnObjectWalkToObjectAction2::new(self, object, item, player, object));
    }
    pub fn process_abstractstruct_player(&self, payload: &ItemOnObjectStruct, player: &Player) {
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
        let p_id: OpcodeIn = payload.get_opcode().cast::<OpcodeIn>();
        player.reset_all();
        let mut object: GameObject = null();
        let mut item: Item = null();
        let packet_one: OpcodeIn = OpcodeIn::USE_WITH_BOUNDARY;
        let packet_two: OpcodeIn = OpcodeIn::USE_ITEM_ON_SCENERY;
        if p_id == packet_one {
            object = player.get_view_area().get_wall_object_with_dir(&Point::location(payload.f().coord_object.get().get_x(), payload.f().coord_object.get().get_y()), payload.f().direction.get());
            if object.is_null() {
                player.set_suspicious_player(true, &s("item on null door"));
                player.reset_path();
                return;
            }
            let dir: i32 = object.get_direction();
            let slot_id: i32 = payload.f().slot_id.get();
            item = player.get_carried_items().get_inventory().get(slot_id);
            if object.get_type() == 0 || item.is_null() || item.get_item_status().get_noted() {
                player.set_suspicious_player(true, &s("item on null equipment slot or something"));
                return;
            }
            self.handle_door(player, &object.get_location(), &object, dir, &item);
        } else if p_id == packet_two {
            object = player.get_view_area().get_game_object(&Point::location(payload.f().coord_object.get().get_x(), payload.f().coord_object.get().get_y()));
            if object.is_null() {
                player.set_suspicious_player(true, &s("item on null GameObject"));
                player.reset_path();
                return;
            }
            let slot_id: i32 = payload.f().slot_id.get();
            item = player.get_carried_items().get_inventory().get(slot_id);
            if object.get_type() == 1 || item.is_null() {
                player.set_suspicious_player(true, &s("null item or object"));
                return;
            }
            if item.get_item_status().get_noted() && !((object.get_id() == 18 || object.get_id() == 17) && object.get_location().is_in_seers_party_hall()) {
                player.message(&s("Nothing interesting happens"));
                return;
            }
            self.handle_object(player, &object.get_location(), &object, &item);
        }
    }
}

class! {
    pub ItemUseOnObjectWalkToObjectAction1(ItemUseOnObjectWalkToObjectAction1Fields): WalkToObjectAction, "com.openrsc.server.net.rsc.handlers.ItemUseOnObject$1" [] {
        outer: ItemUseOnObject,
        c_object: GameObject,
        c_item: Item,
    }
    methods {
        WALK_TO_ACTION_EXECUTE_INTERNAL: fn(&Obj) = |this| ItemUseOnObjectWalkToObjectAction1::of(this).execute_internal();
    }
}

impl ItemUseOnObjectWalkToObjectAction1 {
    pub fn new(outer: &ItemUseOnObject, c_object: &GameObject, c_item: &Item, owner: &Player, object: &GameObject) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.f().c_object.set(c_object.clone());
        this.f().c_item.set(c_item.clone());
        this.init(owner, object);
        this
    }
    pub fn init(&self, owner: &Player, object: &GameObject) {
        WalkToObjectAction::init(self, owner, object);
    }
    pub fn execute_internal(&self) {
        self.get_player().reset_path();
        let obj: GameObject = self.get_player().get_view_area().get_wall_object_with_dir(&self.f().c_object.get().get_location(), self.f().c_object.get().get_direction());
        if self.get_player().is_busy() || self.get_player().is_ranging() || !self.get_player().get_carried_items().has_catalog_id(self.f().c_item.get().get_catalog_id()) || obj.is_null() || !obj.obj().equals(&self.f().c_object.get().obj()) {
            return;
        }
        self.get_player().reset_all();
        if self.f().c_item.get().get_def(&self.get_player().get_world()).is_members_only() && !self.get_player().get_config().f().member_world.get() {
            self.get_player().message(&self.get_player().f().member_message.get());
            return;
        }
        if self.get_player().get_world().get_server().get_plugin_handler().handle_plugin_4(UseBoundTrigger::CLASS, &self.get_player(), &arr!([self.get_player().obj(), self.f().c_object.get().obj(), self.f().c_item.get().obj()]), self) {
            return;
        }
    }
}

class! {
    pub ItemUseOnObjectWalkToObjectAction2(ItemUseOnObjectWalkToObjectAction2Fields): WalkToObjectAction, "com.openrsc.server.net.rsc.handlers.ItemUseOnObject$2" [] {
        outer: ItemUseOnObject,
        c_object: GameObject,
        c_item: Item,
    }
    methods {
        WALK_TO_ACTION_EXECUTE_INTERNAL: fn(&Obj) = |this| ItemUseOnObjectWalkToObjectAction2::of(this).execute_internal();
    }
}

impl ItemUseOnObjectWalkToObjectAction2 {
    pub fn new(outer: &ItemUseOnObject, c_object: &GameObject, c_item: &Item, owner: &Player, object: &GameObject) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.f().c_object.set(c_object.clone());
        this.f().c_item.set(c_item.clone());
        this.init(owner, object);
        this
    }
    pub fn init(&self, owner: &Player, object: &GameObject) {
        WalkToObjectAction::init(self, owner, object);
    }
    pub fn execute_internal(&self) {
        self.get_player().reset_path();
        let obj: GameObject = self.get_player().get_view_area().get_game_object_3(self.f().c_object.get().get_id(), self.f().c_object.get().get_x(), self.f().c_object.get().get_y());
        if obj.is_null() || self.get_player().is_busy() || self.get_player().is_ranging() || !self.get_player().get_carried_items().get_inventory().contains(&self.f().c_item.get()) || !self.get_player().at_object(&self.f().c_object.get()) || obj.is_null() {
            return;
        }
        self.get_player().reset_all();
        if self.f().c_item.get().get_def(&self.get_player().get_world()).is_members_only() && !self.get_player().get_config().f().member_world.get() {
            self.get_player().message(&self.get_player().f().member_message.get());
            return;
        }
        if self.get_player().get_world().get_server().get_plugin_handler().handle_plugin_4(UseLocTrigger::CLASS, &self.get_player(), &arr!([self.get_player().obj(), self.f().c_object.get().obj(), self.f().c_item.get().obj()]), self) {
            return;
        }
    }
}
