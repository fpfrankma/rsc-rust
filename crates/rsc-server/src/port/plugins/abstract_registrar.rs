// Translated from com.openrsc.server.plugins.AbstractRegistrar by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub AbstractRegistrar(AbstractRegistrarFields): Obj, "com.openrsc.server.plugins.AbstractRegistrar" [] {
    }
    methods {
    }
}

impl AbstractRegistrar {
    pub fn init(&self) {
    }
    pub fn init_(&self, server: &Server) {
        match self.find::<fn(&Obj, &Server)>(ABSTRACT_REGISTRAR_INIT_) {
            Some(found) => found(self.obj_ref(), server),
            None => missing("plugins.AbstractRegistrar.init(com.openrsc.server.Server)"),
        }
    }
}
