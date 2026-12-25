// Translated from com.openrsc.server.event.MiniEvent by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub MiniEvent(MiniEventFields): SingleEvent, "com.openrsc.server.event.MiniEvent" [] {
    }
    methods {
    }
}

impl MiniEvent {
    pub fn init(&self, world: &World, owner: &Player, delay: i32, descriptor: &Str) {
        SingleEvent::init(self, world, owner, delay, descriptor);
    }
    pub fn action(&self) {
        match self.find::<fn(&Obj)>(SINGLE_EVENT_ACTION) {
            Some(found) => found(self.obj_ref()),
            None => missing("event.MiniEvent.action()"),
        }
    }
}
