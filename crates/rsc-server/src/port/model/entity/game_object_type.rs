// Translated from com.openrsc.server.model.entity.GameObjectType by tools/translate. Do not edit.

use crate::prelude::*;

java_enum! {
    pub GameObjectType(GameObjectTypeFields) "com.openrsc.server.model.entity.GameObjectType" [] {
        label: Str,
        id: i32,
    }
    constants {
        SCENERY = 0 => |it| it.init(&s("Scenery"), 0);
        BOUNDARY = 1 => |it| it.init(&s("Boundary"), 1);
    }
}

impl GameObjectType {
    pub fn init(&self, label: &Str, type_: i32) {
        self.f().label.set(label.clone());
        self.f().id.set(type_);
    }
    pub fn get_id(&self) -> i32 {
        return self.f().id.get();
    }
    pub fn get_label(&self) -> Str {
        return self.f().label.get();
    }
    pub fn from_int(value: i32) -> GameObjectType {
        return if value == GameObjectType::SCENERY.get_id() { GameObjectType::SCENERY } else { GameObjectType::BOUNDARY };
    }
    pub fn to_string(&self) -> Str {
        return self.get_label();
    }
}
