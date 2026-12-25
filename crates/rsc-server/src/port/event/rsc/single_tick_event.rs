// Translated from com.openrsc.server.event.rsc.SingleTickEvent by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub SingleTickEvent(SingleTickEventFields): GameTickEvent, "com.openrsc.server.event.rsc.SingleTickEvent" [] {
    }
    methods {
        GAME_TICK_EVENT_RUN: fn(&Obj) = |this| SingleTickEvent::of(this).run();
    }
}

impl SingleTickEvent {
    pub fn init(&self, world: &World, owner: &Mob, ticks: i32, description: &Str) {
        self.init_5(world, owner, ticks, description, DuplicationStrategy::ONE_PER_MOB);
    }
    pub fn init_5(&self, world: &World, owner: &Mob, ticks: i32, description: &Str, duplication_strategy: DuplicationStrategy) {
        GameTickEvent::init(self, world, owner, ticks as i64, description, duplication_strategy);
    }
    pub fn action(&self) {
        match self.find::<fn(&Obj)>(SINGLE_TICK_EVENT_ACTION) {
            Some(found) => found(self.obj_ref()),
            None => missing("event.rsc.SingleTickEvent.action()"),
        }
    }
    pub fn run(&self) {
        self.action();
        self.stop();
    }
}
