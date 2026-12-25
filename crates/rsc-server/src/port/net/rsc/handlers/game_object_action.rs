// Translated from com.openrsc.server.net.rsc.handlers.GameObjectAction by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub GameObjectAction(GameObjectActionFields): Obj, "com.openrsc.server.net.rsc.handlers.GameObjectAction" [PayloadProcessor] {
    }
    methods {
        PAYLOAD_PROCESSOR_PROCESS_ABSTRACTSTRUCT_PLAYER: fn(&Obj, &AbstractStruct, &Player) = |this, payload, player| GameObjectAction::of(this).process_abstractstruct_player(&payload.cast(), player);
    }
}

impl GameObjectAction {
    pub fn process_abstractstruct_player(&self, payload: &TargetObjectStruct, player: &Player) {
        let p_id: OpcodeIn = payload.get_opcode().cast::<OpcodeIn>();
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
        if p_id == OpcodeIn::OBJECT_COMMAND {
            player.f().click.set(0);
        } else if p_id == OpcodeIn::OBJECT_COMMAND2 {
            player.f().click.set(1);
        } else {
            return;
        }
        player.reset_all();
        let x: i32 = payload.f().coord_object.get().get_x();
        let y: i32 = payload.f().coord_object.get().get_y();
        if x < 0 || y < 0 {
            player.set_suspicious_player(true, &s("bad game object coordinates"));
            return;
        }
        let object: GameObject = player.get_view_area().get_game_object(&Point::location(x, y));
        if object.is_null() {
            player.set_suspicious_player(true, &s("game object action null object"));
            return;
        }
        player.set_walk_to_action(&GameObjectActionWalkToObjectAction1::new(self, &object, player, &object));
    }
}

class! {
    pub GameObjectActionWalkToObjectAction1(GameObjectActionWalkToObjectAction1Fields): WalkToObjectAction, "com.openrsc.server.net.rsc.handlers.GameObjectAction$1" [] {
        outer: GameObjectAction,
        c_object: GameObject,
    }
    methods {
        WALK_TO_ACTION_EXECUTE_INTERNAL: fn(&Obj) = |this| GameObjectActionWalkToObjectAction1::of(this).execute_internal();
    }
}

impl GameObjectActionWalkToObjectAction1 {
    pub fn new(outer: &GameObjectAction, c_object: &GameObject, owner: &Player, object: &GameObject) -> Self {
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
        self.get_player().reset_path();
        let def: GameObjectDef = self.f().c_object.get().get_game_object_def();
        if self.get_player().is_busy() || !self.get_player().at_object(&self.f().c_object.get()) || self.get_player().is_ranging() || def.is_null() {
            return;
        }
        self.get_player().reset_all();
        let command: Str = (if self.get_player().f().click.get() == 0 { def.get_command1() } else { def.get_command2() }).to_lower_case();
        let player_direction: i32 = self.get_player().get_sprite();
        if self.get_player().get_world().get_server().get_plugin_handler().handle_plugin_4(OpLocTrigger::CLASS, &self.get_player(), &arr!([self.get_player().obj(), self.f().c_object.get().obj(), command.obj()]), self) {
            self.get_player().set_sprite(player_direction);
        }
    }
}
