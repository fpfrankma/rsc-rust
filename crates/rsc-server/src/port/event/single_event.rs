// Translated from com.openrsc.server.event.SingleEvent by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub SingleEvent(SingleEventFields): DelayedEvent, "com.openrsc.server.event.SingleEvent" [] {
    }
    methods {
        GAME_TICK_EVENT_RUN: fn(&Obj) = |this| SingleEvent::of(this).run();
    }
}

impl SingleEvent {
    pub fn init(&self, world: &World, owner: &Player, delay: i32, descriptor: &Str) {
        DelayedEvent::init(self, world, owner, delay as i64, descriptor);
    }
    pub fn init_5(&self, world: &World, owner: &Player, delay: i32, descriptor: &Str, duplication_strategy: DuplicationStrategy) {
        DelayedEvent::init_5(self, world, owner, delay as i64, descriptor, duplication_strategy);
    }
    pub fn action(&self) {
        match self.find::<fn(&Obj)>(SINGLE_EVENT_ACTION) {
            Some(found) => found(self.obj_ref()),
            None => missing("event.SingleEvent.action()"),
        }
    }
    pub fn run(&self) {
        self.action();
        GameTickEvent::f(self).running.set(false);
    }
}
