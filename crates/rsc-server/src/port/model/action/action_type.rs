// Translated from com.openrsc.server.model.action.ActionType by tools/translate. Do not edit.

use crate::prelude::*;

java_enum! {
    pub ActionType(ActionTypeFields) "com.openrsc.server.model.action.ActionType" [] {
    }
    constants {
        ATTACK = 0 => |it| it.init();
        ATTACKMAGIC = 1 => |it| it.init();
        OTHER = 2 => |it| it.init();
    }
}

impl ActionType {
    pub fn init(&self) {
    }
}
