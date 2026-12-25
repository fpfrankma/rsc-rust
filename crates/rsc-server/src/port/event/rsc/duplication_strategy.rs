// Translated from com.openrsc.server.event.rsc.DuplicationStrategy by tools/translate. Do not edit.

use crate::prelude::*;

java_enum! {
    pub DuplicationStrategy(DuplicationStrategyFields) "com.openrsc.server.event.rsc.DuplicationStrategy" [] {
    }
    constants {
        ONE_PER_MOB = 0 => |it| it.init();
        ONE_PER_SERVER = 1 => |it| it.init();
        ALLOW_MULTIPLE = 2 => |it| it.init();
    }
}

impl DuplicationStrategy {
    pub fn init(&self) {
    }
}
