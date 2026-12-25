// Translated from com.openrsc.server.model.entity.player.ScriptContext by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub ScriptContext(ScriptContextFields): Obj, "com.openrsc.server.model.entity.player.ScriptContext" [] {
        world: World,
        plugin_task: PluginTask,
        owner_index: Option<i32>,
        current_action: Action,
        entity_type: StatesEntityType,
        entity_interacting_coordinate: Point,
        entity_interacting_index: Option<i32>,
        interacting_coordinate: Point,
        execution_flag: Option<bool>,
        stopping: Option<bool>,
        interrupted: Option<bool>,
        batch: Batch,
    }
    methods {
    }
}

impl ScriptContext {
    pub fn new(world: &World, plugin_task: &PluginTask, owner_index: Option<i32>) -> Self {
        let this = Self::create();
        this.init(world, plugin_task, owner_index);
        this
    }
    pub fn init(&self, world: &World, plugin_task: &PluginTask, owner_index: Option<i32>) {
        self.f().world.set(world.clone());
        self.f().owner_index.set(owner_index);
        self.f().plugin_task.set(plugin_task.clone());
        self.f().current_action.set(Action::idle);
        self.f().entity_type.set(Action::idle.get_default_entity_type());
        self.f().entity_interacting_index.set(null());
        self.f().interacting_coordinate.set(null());
        self.f().execution_flag.set(Some(false));
        self.f().interrupted.set(Some(false));
        self.f().batch.set(null());
        self.f().stopping.set(Some(false));
    }
    pub fn get_context_player(&self) -> Player {
        if self.f().owner_index.get().is_null() || self.get_world().is_null() {
            return null();
        }
        return self.get_world().get_player(self.f().owner_index.get().unwrap());
    }
    pub fn get_interacting_npc(&self) -> Npc {
        if self.get_context_player().is_null() && !self.f().stopping.get().unwrap() {
            return null();
        }
        if self.get_entity_type() != StatesEntityType::NPC {
            return null();
        }
        if self.f().entity_interacting_index.get().is_null() {
            return null();
        }
        return self.get_world().get_npc(self.f().entity_interacting_index.get().unwrap());
    }
    pub fn lock(&self) {
    }
    pub fn unlock(&self) {
    }
    pub fn set_interacting_coordinate(&self, coordinate: &Point) {
        if self.get_context_player().is_null() {
            return;
        }
        self.f().interacting_coordinate.set(coordinate.clone());
    }
    pub fn set_interacting_npc(&self, npc: &Npc) {
        if self.get_context_player().is_null() && !self.f().stopping.get().unwrap() {
            return;
        }
        let old_npc: Npc = self.get_interacting_npc();
        if !old_npc.is_null() {
            old_npc.set_busy(false);
            if old_npc.get_interacting_player().same(&self.get_context_player()) {
                old_npc.set_npc_interaction(null());
                old_npc.set_interacting_player(&null());
            }
        }
        self.unlock();
        npc.set_busy(true);
        self.f().entity_interacting_index.set(Some(npc.get_index()));
        self.f().entity_interacting_coordinate.set(null());
        self.set_entity_type(StatesEntityType::NPC);
        self.lock();
    }
    pub fn set_interacting_player(&self, player: &Player) {
        if self.get_context_player().is_null() {
            return;
        }
        let old_npc: Npc = self.get_interacting_npc();
        if !old_npc.is_null() {
            old_npc.set_busy(false);
            if old_npc.get_interacting_player().same(&self.get_context_player()) {
                old_npc.set_npc_interaction(null());
                old_npc.set_interacting_player(&null());
            }
        }
        self.unlock();
        self.f().entity_interacting_index.set(Some(player.get_index()));
        self.f().entity_interacting_coordinate.set(null());
        self.set_entity_type(StatesEntityType::PLAYER);
        self.lock();
    }
    pub fn set_interacting_ground_item(&self, ground_item: &GroundItem) {
        if self.get_context_player().is_null() {
            return;
        }
        let old_npc: Npc = self.get_interacting_npc();
        if !old_npc.is_null() {
            old_npc.set_busy(false);
            if old_npc.get_interacting_player().same(&self.get_context_player()) {
                old_npc.set_npc_interaction(null());
                old_npc.set_interacting_player(&null());
            }
        }
        self.unlock();
        self.f().entity_interacting_index.set(Some(ground_item.get_id()));
        self.f().entity_interacting_coordinate.set(ground_item.get_location());
        self.set_entity_type(StatesEntityType::GROUND_ITEM);
        self.lock();
    }
    pub fn set_interacting_location(&self, location: &GameObject) {
        if self.get_context_player().is_null() {
            return;
        }
        let old_npc: Npc = self.get_interacting_npc();
        if !old_npc.is_null() {
            old_npc.set_busy(false);
            if old_npc.get_interacting_player().same(&self.get_context_player()) {
                old_npc.set_npc_interaction(null());
                old_npc.set_interacting_player(&null());
            }
        }
        self.unlock();
        self.f().entity_interacting_index.set(Some(location.get_id()));
        self.f().entity_interacting_coordinate.set(location.get_location());
        self.set_entity_type(StatesEntityType::LOCATION);
        self.lock();
    }
    pub fn set_interacting_boundary(&self, boundary: &GameObject) {
        if self.get_context_player().is_null() {
            return;
        }
        let old_npc: Npc = self.get_interacting_npc();
        if !old_npc.is_null() {
            old_npc.set_busy(false);
            if old_npc.get_interacting_player().same(&self.get_context_player()) {
                old_npc.set_npc_interaction(null());
                old_npc.set_interacting_player(&null());
            }
        }
        self.unlock();
        self.f().entity_interacting_index.set(Some(boundary.get_id()));
        self.f().entity_interacting_coordinate.set(boundary.get_location());
        self.set_entity_type(StatesEntityType::BOUNDARY);
        self.lock();
    }
    pub fn set_interacting_inventory(&self, index: Option<i32>) {
        if self.get_context_player().is_null() {
            return;
        }
        let old_npc: Npc = self.get_interacting_npc();
        if !old_npc.is_null() {
            old_npc.set_busy(false);
            if old_npc.get_interacting_player().same(&self.get_context_player()) {
                old_npc.set_npc_interaction(null());
                old_npc.set_interacting_player(&null());
            }
        }
        self.unlock();
        self.f().entity_interacting_index.set(index);
        self.f().entity_interacting_coordinate.set(self.get_context_player().get_location());
        self.set_entity_type(StatesEntityType::INVENTORY_ITEM);
        self.lock();
    }
    pub fn set_interacting_nothing(&self) {
        if self.get_context_player().is_null() && !self.f().stopping.get().unwrap() {
            return;
        }
        let old_npc: Npc = self.get_interacting_npc();
        if !old_npc.is_null() {
            if self.get_context_player().get_multi_ended_early() {
                self.get_context_player().set_multi_ended_early(false);
            } else {
                old_npc.set_busy(false);
                if old_npc.get_interacting_player().same(&self.get_context_player()) {
                    old_npc.set_npc_interaction(null());
                    old_npc.set_interacting_player(&null());
                }
            }
        }
        self.unlock();
        self.f().entity_interacting_index.set(null());
        self.f().entity_interacting_coordinate.set(null());
        self.set_entity_type(StatesEntityType::NONE);
        self.lock();
    }
    pub fn set_initial_interaction(&self, entity_type: StatesEntityType, interacting_object: &Object) {
        match entity_type.checked() {
            StatesEntityType::PLAYER => {
                self.set_interacting_player(&interacting_object.cast::<Player>());
            }
            StatesEntityType::NPC => {
                self.set_interacting_npc(&interacting_object.cast::<Npc>());
            }
            StatesEntityType::LOCATION => {
                self.set_interacting_location(&interacting_object.cast::<GameObject>());
            }
            StatesEntityType::BOUNDARY => {
                self.set_interacting_boundary(&interacting_object.cast::<GameObject>());
            }
            StatesEntityType::GROUND_ITEM => {
                self.set_interacting_ground_item(&interacting_object.cast::<GroundItem>());
            }
            StatesEntityType::INVENTORY_ITEM => {
                self.set_interacting_inventory(interacting_object.cast::<Option<i32>>());
            }
            StatesEntityType::COORDINATE => {
                self.set_entity_type(StatesEntityType::NONE);
                self.set_interacting_coordinate(&interacting_object.cast::<Point>());
                self.set_interacting_nothing();
            }
            StatesEntityType::NONE => {
                self.set_interacting_nothing();
            }
            _ => {
            }
        }
    }
    pub fn start_script(&self, action: Action, script_data: &Array<Object>) {
        self.set_current_action(action);
        let npc: Npc = self.get_interacting_npc();
        if !self.get_context_player().is_null() {
            self.get_context_player().set_busy(true);
            self.get_context_player().add_owned_plugin(&self.get_plugin_task());
        }
        if script_data.len() > 1 {
            self.set_initial_interaction(action.get_default_entity_type(), &script_data.at(1));
        }
    }
    pub fn end_script(&self) {
        self.f().stopping.set(Some(true));
        self.set_interacting_nothing();
        if !self.get_context_player().is_null() {
            self.get_context_player().remove_owned_plugin(&self.get_plugin_task());
            if self.get_context_player().get_owned_plugins().is_empty() {
                self.get_context_player().set_busy(false);
                self.get_context_player().set_npc_interaction(null());
                if !self.get_context_player().get_interacting_npc().is_null() && !self.get_context_player().get_interacting_npc().get_interacting_player().is_null() && self.get_context_player().get_interacting_npc().get_interacting_player().obj().equals(&self.get_context_player().obj()) {
                    self.get_context_player().get_interacting_npc().set_interacting_player(&null());
                }
                self.get_context_player().set_interacting_npc(&null());
            }
        }
        self.f().current_action.set(Action::idle);
        self.f().interacting_coordinate.set(null());
        if !self.get_batch().is_null() {
            if self.f().batch.get().is_showing_bar() {
                self.f().batch.get().stop();
            }
            self.f().batch.set(null());
        }
        self.f().stopping.set(Some(false));
    }
    pub fn get_entity_type(&self) -> StatesEntityType {
        return self.f().entity_type.get();
    }
    pub fn get_world(&self) -> World {
        return self.f().world.get();
    }
    pub fn get_plugin_task(&self) -> PluginTask {
        return self.f().plugin_task.get();
    }
    pub fn set_current_action(&self, current_action: Action) {
        self.f().current_action.set(current_action);
    }
    pub fn set_entity_type(&self, entity_type: StatesEntityType) {
        self.f().entity_type.set(entity_type);
    }
    pub fn get_batch(&self) -> Batch {
        let player: Player = self.get_context_player();
        if player.is_null() {
            return null();
        }
        return self.f().batch.get();
    }
    pub fn set_batch(&self, new_batch: &Batch) {
        let player: Player = self.get_context_player();
        if player.is_null() {
            return;
        }
        self.f().batch.set(new_batch.clone());
    }
    pub fn set_interrupted(&self, interrupted: Option<bool>) {
        self.f().interrupted.set(interrupted);
    }
    pub fn set_execution_flag(&self, set: Option<bool>) {
        self.f().execution_flag.set(set);
    }
}
