// Translated from com.openrsc.server.model.entity.EntityType by tools/translate. Do not edit.

use crate::prelude::*;

java_enum! {
    pub EntityEntityType(EntityEntityTypeFields) "com.openrsc.server.model.entity.EntityType" [] {
    }
    constants {
        PLAYER = 0 => |it| it.init();
        NPC = 1 => |it| it.init();
        GAME_OBJECT = 2 => |it| it.init();
        GROUND_ITEM = 3 => |it| it.init();
    }
}

impl EntityEntityType {
    pub fn init(&self) {
    }
}
