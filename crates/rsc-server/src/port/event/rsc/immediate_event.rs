// Translated from com.openrsc.server.event.rsc.ImmediateEvent by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub ImmediateEvent(ImmediateEventFields): SingleTickEvent, "com.openrsc.server.event.rsc.ImmediateEvent" [] {
    }
    methods {
    }
}

impl ImmediateEvent {
    pub fn init(&self, world: &World, descriptor: &Str) {
        self.init_3(world, &null(), descriptor);
    }
    pub fn init_3(&self, world: &World, mob: &Mob, descriptor: &Str) {
        SingleTickEvent::init(self, world, mob, 0, descriptor);
    }
}
