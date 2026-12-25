// Translated from com.openrsc.server.external.TileDef by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub TileDef(TileDefFields): Obj, "com.openrsc.server.external.TileDef" [] {
        object_type: i32,
    }
    methods {
    }
}

impl TileDef {
    pub fn get_object_type(&self) -> i32 {
        return self.f().object_type.get();
    }
}
