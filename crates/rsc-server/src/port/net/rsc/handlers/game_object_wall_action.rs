// Translated from com.openrsc.server.net.rsc.handlers.GameObjectWallAction by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub GameObjectWallAction(GameObjectWallActionFields): Obj, "com.openrsc.server.net.rsc.handlers.GameObjectWallAction" [PayloadProcessor] {
    }
    methods {
        PAYLOAD_PROCESSOR_PROCESS_ABSTRACTSTRUCT_PLAYER: fn(&Obj, &AbstractStruct, &Player) = |this, payload, player| GameObjectWallAction::of(this).process_abstractstruct_player(&payload.cast(), player);
    }
}

impl GameObjectWallAction {
    pub fn process_abstractstruct_player(&self, payload: &TargetObjectStruct, player: &Player) {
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
        let p_id: OpcodeIn = payload.get_opcode().cast::<OpcodeIn>();
        if p_id == OpcodeIn::INTERACT_WITH_BOUNDARY {
            player.f().click.set(0);
        } else if p_id == OpcodeIn::INTERACT_WITH_BOUNDARY2 {
            player.f().click.set(1);
        } else {
            return;
        }
        let x: i32 = payload.f().coord_object.get().get_x();
        let y: i32 = payload.f().coord_object.get().get_y();
        let dir: i32 = payload.f().direction.get();
        if x < 0 || y < 0 || dir < 0 {
            player.set_suspicious_player(true, &s("bad game object wall coordinates"));
            return;
        }
        let object: GameObject = player.get_view_area().get_wall_object_with_dir(&Point::location(x, y), dir);
        if object.is_null() {
            player.set_suspicious_player(true, &s("game object wall has null object"));
            return;
        }
        player.set_walk_to_action(&GameObjectWallActionWalkToObjectAction1::new(self, &object, player, &object));
    }
}

class! {
    pub GameObjectWallActionWalkToObjectAction1(GameObjectWallActionWalkToObjectAction1Fields): WalkToObjectAction, "com.openrsc.server.net.rsc.handlers.GameObjectWallAction$1" [] {
        outer: GameObjectWallAction,
        c_object: GameObject,
    }
    methods {
        WALK_TO_ACTION_EXECUTE_INTERNAL: fn(&Obj) = |this| GameObjectWallActionWalkToObjectAction1::of(this).execute_internal();
    }
}

impl GameObjectWallActionWalkToObjectAction1 {
    pub fn new(outer: &GameObjectWallAction, c_object: &GameObject, owner: &Player, object: &GameObject) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.f().c_object.set(c_object.clone());
        this.init(owner, object);
        this
    }
    pub fn init(&self, owner: &Player, object: &GameObject) {
        WalkToObjectAction::init(self, owner, object);
    }
    pub fn execute_internal(&self) {
        let def: DoorDef = self.f().c_object.get().get_door_def();
        if self.get_player().is_busy() || self.get_player().is_ranging() || def.is_null() {
            return;
        }
        if self.get_player().get_world().get_server().get_plugin_handler().handle_plugin_4(OpBoundTrigger::CLASS, &self.get_player(), &arr!([self.get_player().obj(), self.f().c_object.get().obj(), self.get_player().f().click.get().obj()]), self) {
            return;
        }
        self.get_player().reset_all();
        let command: Str = (if self.get_player().f().click.get() == 0 { def.get_command1() } else { def.get_command2() }).to_lower_case();
        let tele_point: Point = self.get_player().get_world().get_server().get_entity_handler().get_object_tele_point(&self.f().c_object.get().get_location(), &command).up();
        if !tele_point.is_null() {
            self.get_player().teleport_3(tele_point.get_x(), tele_point.get_y(), false);
        }
    }
}
