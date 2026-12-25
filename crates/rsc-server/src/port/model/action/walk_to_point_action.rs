// Translated from com.openrsc.server.model.action.WalkToPointAction by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub WalkToPointAction(WalkToPointActionFields): WalkToAction, "com.openrsc.server.model.action.WalkToPointAction" [] {
        radius: i32,
    }
    methods {
        WALK_TO_ACTION_SHOULD_EXECUTE_INTERNAL: fn(&Obj) -> bool = |this| WalkToPointAction::of(this).should_execute_internal();
    }
}

impl WalkToPointAction {
    pub fn init(&self, owner: &Player, action_location: &Point, radius: i32) {
        WalkToAction::init(self, owner, action_location);
        self.f().radius.set(radius);
    }
    pub fn should_execute_internal(&self) -> bool {
        return self.get_player().get_location().get_distance_pythagoras(&self.get_location()) <= self.f().radius.get();
    }
}
