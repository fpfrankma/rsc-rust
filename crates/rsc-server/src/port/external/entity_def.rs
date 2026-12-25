// Translated from com.openrsc.server.external.EntityDef by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub EntityDef(EntityDefFields): Obj, "com.openrsc.server.external.EntityDef" [] {
        description: Str,
        name: Str,
    }
    methods {
    }
}

impl EntityDef {
    pub fn init(&self) {
    }
    pub fn get_name(&self) -> Str {
        match self.find::<fn(&Obj) -> Str>(ENTITY_DEF_GET_NAME) {
            Some(found) => found(self.obj_ref()),
            None => self.entity_def_get_name(),
        }
    }
    pub fn entity_def_get_name(&self) -> Str {
        return self.f().name.get();
    }
}
