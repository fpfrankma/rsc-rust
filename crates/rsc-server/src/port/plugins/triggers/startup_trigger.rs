// Translated from com.openrsc.server.plugins.triggers.StartupTrigger by tools/translate. Do not edit.

use crate::prelude::*;

interface! { pub StartupTrigger "com.openrsc.server.plugins.triggers.StartupTrigger" [] }

impl StartupTrigger {
    pub fn on_startup<'a>(&'a self) -> Later<'a, ()> {
        match self.find::<for<'b> fn(&'b Obj) -> Later<'b, ()>>(STARTUP_TRIGGER_ON_STARTUP) {
            Some(found) => found(self.obj_ref()),
            None => missing("plugins.triggers.StartupTrigger.onStartup()"),
        }
    }
    pub fn block_startup(&self) -> bool {
        match self.find::<fn(&Obj) -> bool>(STARTUP_TRIGGER_BLOCK_STARTUP) {
            Some(found) => found(self.obj_ref()),
            None => missing("plugins.triggers.StartupTrigger.blockStartup()"),
        }
    }
}
