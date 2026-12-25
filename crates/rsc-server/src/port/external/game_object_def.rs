// Translated from com.openrsc.server.external.GameObjectDef by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub GameObjectDef(GameObjectDefFields): EntityDef, "com.openrsc.server.external.GameObjectDef" [] {
        command1: Str,
        command2: Str,
        height: i32,
        object_model: Str,
        type_: i32,
        width: i32,
    }
    methods {
    }
}

impl GameObjectDef {
    pub fn get_command1(&self) -> Str {
        return self.f().command1.get().to_lower_case();
    }
    pub fn get_command2(&self) -> Str {
        return self.f().command2.get().to_lower_case();
    }
    pub fn get_height(&self) -> i32 {
        return self.f().height.get();
    }
    pub fn get_object_model(&self) -> Str {
        return self.f().object_model.get();
    }
    pub fn get_type(&self) -> i32 {
        return self.f().type_.get();
    }
    pub fn get_width(&self) -> i32 {
        return self.f().width.get();
    }
}
