// Translated from com.openrsc.server.model.entity.UnregisterForcefulness by tools/translate. Do not edit.

use crate::prelude::*;

java_enum! {
    pub UnregisterForcefulness(UnregisterForcefulnessFields) "com.openrsc.server.model.entity.UnregisterForcefulness" [] {
    }
    constants {
        FAIL_IN_COMBAT = 0 => |it| it.init();
        WAIT_UNTIL_COMBAT_ENDS = 1 => |it| it.init();
        FORCED = 2 => |it| it.init();
    }
}

impl UnregisterForcefulness {
    pub fn init(&self) {
    }
}
