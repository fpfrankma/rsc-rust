// Translated from com.openrsc.server.model.states.CombatState by tools/translate. Do not edit.

use crate::prelude::*;

java_enum! {
    pub CombatState(CombatStateFields) "com.openrsc.server.model.states.CombatState" [] {
    }
    constants {
        ERROR = 0 => |it| it.init();
        LOST = 1 => |it| it.init();
        RUNNING = 2 => |it| it.init();
        WAITING = 3 => |it| it.init();
        WON = 4 => |it| it.init();
    }
}

impl CombatState {
    pub fn init(&self) {
    }
}
