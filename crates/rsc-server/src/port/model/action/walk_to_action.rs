// Translated from com.openrsc.server.model.action.WalkToAction by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub WalkToAction(WalkToActionFields): Obj, "com.openrsc.server.model.action.WalkToAction" [] {
        player: Player,
        location: Point,
        executed: bool,
    }
    methods {
    }
}

impl WalkToAction {
    pub fn init(&self, player: &Player, location: &Point) {
        self.f().player.set(player.clone());
        self.f().location.set(location.clone());
        self.f().executed.set(false);
    }
    pub fn execute(&self) {
        self.execute_internal();
        self.finish_execution();
    }
    pub fn finish_execution(&self) {
        self.set_executed(true);
        self.f().player.get().set_last_executed_walk_to_action(self);
    }
    pub fn should_execute(&self) -> bool {
        return !self.is_executed() && self.should_execute_internal();
    }
    pub fn execute_internal(&self) {
        match self.find::<fn(&Obj)>(WALK_TO_ACTION_EXECUTE_INTERNAL) {
            Some(found) => found(self.obj_ref()),
            None => missing("model.action.WalkToAction.executeInternal()"),
        }
    }
    pub fn should_execute_internal(&self) -> bool {
        match self.find::<fn(&Obj) -> bool>(WALK_TO_ACTION_SHOULD_EXECUTE_INTERNAL) {
            Some(found) => found(self.obj_ref()),
            None => missing("model.action.WalkToAction.shouldExecuteInternal()"),
        }
    }
    pub fn get_player(&self) -> Player {
        return self.f().player.get();
    }
    pub fn get_location(&self) -> Point {
        return self.f().location.get();
    }
    pub fn is_executed(&self) -> bool {
        return self.f().executed.get();
    }
    pub fn set_executed(&self, executed: bool) {
        self.f().executed.set(executed);
    }
    pub fn is_pv_p_attack(&self) -> bool {
        match self.find::<fn(&Obj) -> bool>(WALK_TO_ACTION_IS_PV_P_ATTACK) {
            Some(found) => found(self.obj_ref()),
            None => self.walk_to_action_is_pv_p_attack(),
        }
    }
    pub fn walk_to_action_is_pv_p_attack(&self) -> bool {
        return false;
    }
}
