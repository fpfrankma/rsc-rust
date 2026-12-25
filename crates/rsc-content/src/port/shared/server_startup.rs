// Translated from com.openrsc.server.plugins.shared.ServerStartup by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub ServerStartup(ServerStartupFields): Obj, "com.openrsc.server.plugins.shared.ServerStartup" [StartupTrigger] {
    }
    methods {
        STARTUP_TRIGGER_ON_STARTUP: for<'b> fn(&'b Obj) -> Later<'b, ()> = |this| ServerStartup::of(this).on_startup();
        STARTUP_TRIGGER_BLOCK_STARTUP: fn(&Obj) -> bool = |this| ServerStartup::of(this).block_startup();
    }
}

impl ServerStartup {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn on_startup<'a>(&'a self) -> Later<'a, ()> {
        Box::pin(async move {
        })
    }
    pub fn block_startup(&self) -> bool {
        return false;
    }
}
