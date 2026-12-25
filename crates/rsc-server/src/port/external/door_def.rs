// Translated from com.openrsc.server.external.DoorDef by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub DoorDef(DoorDefFields): EntityDef, "com.openrsc.server.external.DoorDef" [] {
        command1: Str,
        command2: Str,
        door_type: i32,
        unknown: i32,
    }
    methods {
    }
}

impl DoorDef {
    pub fn get_command1(&self) -> Str {
        return self.f().command1.get().to_lower_case();
    }
    pub fn get_command2(&self) -> Str {
        return self.f().command2.get().to_lower_case();
    }
    pub fn get_door_type(&self) -> i32 {
        return self.f().door_type.get();
    }
    pub fn get_unknown(&self) -> i32 {
        return self.f().unknown.get();
    }
}
