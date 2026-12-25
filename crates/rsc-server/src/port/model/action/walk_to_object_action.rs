// Translated from com.openrsc.server.model.action.WalkToObjectAction by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub WalkToObjectAction(WalkToObjectActionFields): WalkToAction, "com.openrsc.server.model.action.WalkToObjectAction" [] {
        object: GameObject,
    }
    methods {
        WALK_TO_ACTION_SHOULD_EXECUTE_INTERNAL: fn(&Obj) -> bool = |this| WalkToObjectAction::of(this).should_execute_internal();
    }
}

impl WalkToObjectAction {
    pub fn init(&self, owner: &Player, object: &GameObject) {
        WalkToAction::init(self, owner, &object.get_location());
        self.f().object.set(object.clone());
    }
    pub fn should_execute_internal(&self) -> bool {
        return self.get_player().at_object(&self.f().object.get());
    }
}
