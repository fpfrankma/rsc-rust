// Translated from com.openrsc.server.event.DelayedEvent by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub DelayedEvent(DelayedEventFields): GameTickEvent, "com.openrsc.server.event.DelayedEvent" [] {
    }
    methods {
        GAME_TICK_EVENT_GET_OWNER: fn(&Obj) -> Mob = |this| DelayedEvent::of(this).get_owner().up();
    }
}

impl DelayedEvent {
    pub fn init(&self, world: &World, owner: &Player, delay_ms: i64, descriptor: &Str) {
        self.init_5(world, owner, delay_ms, descriptor, DuplicationStrategy::ALLOW_MULTIPLE);
    }
    pub fn init_5(&self, world: &World, owner: &Player, delay_ms: i64, descriptor: &Str, duplication_strategy: DuplicationStrategy) {
        GameTickEvent::init(self, world, owner, (f64::ceil((delay_ms as f64) / 640.0_f64) as i32) as i64, descriptor, duplication_strategy);
    }
    pub fn run(&self) {
        match self.find::<fn(&Obj)>(GAME_TICK_EVENT_RUN) {
            Some(found) => found(self.obj_ref()),
            None => missing("event.DelayedEvent.run()"),
        }
    }
    pub fn get_owner(&self) -> Player {
        return GameTickEvent::get_player_owner(self);
    }
}
