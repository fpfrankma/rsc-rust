// Translated from com.openrsc.server.model.entity.KillType by tools/translate. Do not edit.

use crate::prelude::*;

java_enum! {
    pub KillType(KillTypeFields) "com.openrsc.server.model.entity.KillType" [] {
    }
    constants {
        COMBAT = 0 => |it| it.init();
        MAGIC = 1 => |it| it.init();
        RANGED = 2 => |it| it.init();
    }
}

impl KillType {
    pub fn init(&self) {
    }
}
