// Translated from com.openrsc.server.model.states.EntityType by tools/translate. Do not edit.

use crate::prelude::*;

java_enum! {
    pub StatesEntityType(StatesEntityTypeFields) "com.openrsc.server.model.states.EntityType" [] {
        entity_type: i32,
    }
    constants {
        NONE = 0 => |it| it.init(0);
        GROUND_ITEM = 1 => |it| it.init(1);
        INVENTORY_ITEM = 2 => |it| it.init(2);
        NPC = 3 => |it| it.init(3);
        LOCATION = 4 => |it| it.init(4);
        BOUNDARY = 5 => |it| it.init(5);
        PLAYER = 6 => |it| it.init(6);
        COORDINATE = 7 => |it| it.init(7);
    }
}

impl StatesEntityType {
    pub fn init(&self, entity_type: i32) {
        self.f().entity_type.set(entity_type);
    }
    pub fn to_string(&self) -> Str {
        return cat!(self.f().entity_type.get(), "");
    }
}
