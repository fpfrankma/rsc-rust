// Translated from com.openrsc.server.event.custom.HourlyEvent by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub HourlyEvent(HourlyEventFields): DelayedEvent, "com.openrsc.server.event.custom.HourlyEvent" [] {
        life_time: i32,
        started: i64,
        timestamp: i64,
    }
    methods {
        GAME_TICK_EVENT_RUN: fn(&Obj) = |this| HourlyEvent::of(this).run();
    }
}

impl HourlyEvent {
    pub fn run(&self) {
        if (((System::current_time_millis() as f64) / 1000.0) as i64) - self.f().timestamp.get() < 3600 {
            return;
        }
        self.f().timestamp.add(3600);
        self.action();
        if self.get_life_time_left() <= 0 {
            self.stop();
        }
    }
    pub fn get_life_time_left(&self) -> i64 {
        return (self.get_life_time() as i64) - self.get_elapsed_hours();
    }
    pub fn get_elapsed_hours(&self) -> i64 {
        return (self.f().timestamp.get() - self.f().started.get()) / 3600;
    }
    pub fn action(&self) {
        match self.find::<fn(&Obj)>(HOURLY_EVENT_ACTION) {
            Some(found) => found(self.obj_ref()),
            None => self.hourly_event_action(),
        }
    }
    pub fn hourly_event_action(&self) {
    }
    pub fn get_life_time(&self) -> i32 {
        return self.f().life_time.get();
    }
}
