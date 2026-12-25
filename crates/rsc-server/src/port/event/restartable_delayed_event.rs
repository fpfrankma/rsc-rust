// Translated from com.openrsc.server.event.RestartableDelayedEvent by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub RestartableDelayedEvent(RestartableDelayedEventFields): DelayedEvent, "com.openrsc.server.event.RestartableDelayedEvent" [] {
    }
    methods {
    }
}

impl RestartableDelayedEvent {
    pub fn init(&self, world: &World, owner: &Player, delay_ms: i32, descriptor: &Str) {
        DelayedEvent::init(self, world, owner, delay_ms as i64, descriptor);
    }
    pub fn reset(&self) {
        match self.find::<fn(&Obj)>(RESTARTABLE_DELAYED_EVENT_RESET) {
            Some(found) => found(self.obj_ref()),
            None => missing("event.RestartableDelayedEvent.reset()"),
        }
    }
}
