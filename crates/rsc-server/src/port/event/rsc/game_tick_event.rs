// Translated from com.openrsc.server.event.rsc.GameTickEvent by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub GameTickEvent(GameTickEventFields): Obj, "com.openrsc.server.event.rsc.GameTickEvent" [] {
        running: bool,
        owner: Mob,
        world: World,
        delay_ticks: i64,
        ticks_before_run: i64,
        descriptor: Str,
        last_event_duration: i64,
        uuid: Uuid,
        duplication_strategy: DuplicationStrategy,
        times_ran: i32,
    }
    methods {
    }
}

impl GameTickEvent {
    pub fn init(&self, world: &World, owner: &Mob, ticks: i64, descriptor: &Str, duplication_strategy: DuplicationStrategy) {
        self.f().running.set(true);
        self.f().ticks_before_run.set(-1);
        self.f().last_event_duration.set(0);
        self.f().world.set(world.clone());
        self.f().owner.set(owner.clone());
        self.set_descriptor(descriptor);
        self.set_delay_ticks(ticks);
        self.reset_countdown();
        self.f().uuid.set(Uuid::random_uuid());
        self.f().duplication_strategy.set(duplication_strategy);
        self.f().times_ran.set(0);
    }
    pub fn run(&self) {
        match self.find::<fn(&Obj)>(GAME_TICK_EVENT_RUN) {
            Some(found) => found(self.obj_ref()),
            None => missing("event.rsc.GameTickEvent.run()"),
        }
    }
    pub fn do_run(&self) -> i64 {
        self.f().last_event_duration.set(self.get_world().get_server().bench(&Runnable::new({ let this = self.clone(); move || {
            this.tick();
            if this.should_run() {
                this.run();
                this.f().times_ran.add(1);
                this.reset_countdown();
            }
        } })));
        return self.f().last_event_duration.get();
    }
    pub fn call(&self) -> Option<i32> {
        match self.find::<fn(&Obj) -> Option<i32>>(GAME_TICK_EVENT_CALL) {
            Some(found) => found(self.obj_ref()),
            None => self.game_tick_event_call(),
        }
    }
    pub fn game_tick_event_call(&self) -> Option<i32> {
        let result1: Result<Flow<Option<i32>>, Throwable> = attempt(|| {
            self.do_run();
            Flow::Next
        });
        match result1 {
            Ok(Flow::Next) => {}
            Ok(_) => unreachable!(),
            Err(thrown) => {
                {
                    let e = thrown;
                    self.stop();
                    return Some(1);
                }
            }
        }
        return Some(0);
    }
    pub fn should_run(&self) -> bool {
        return self.f().running.get() && self.f().ticks_before_run.get() <= 0;
    }
    pub fn stop(&self) {
        match self.find::<fn(&Obj)>(GAME_TICK_EVENT_STOP) {
            Some(found) => found(self.obj_ref()),
            None => self.game_tick_event_stop(),
        }
    }
    pub fn game_tick_event_stop(&self) {
        self.f().running.set(false);
    }
    pub fn is_running(&self) -> bool {
        return self.f().running.get();
    }
    pub fn set_delay_ticks(&self, delay_ticks: i64) {
        self.f().delay_ticks.set(delay_ticks);
        self.reset_countdown();
    }
    pub fn reset_countdown(&self) {
        self.f().ticks_before_run.set(self.f().delay_ticks.get());
    }
    pub fn tick(&self) {
        self.f().ticks_before_run.sub(1);
    }
    pub fn time_till_next_run(&self) -> i64 {
        return System::current_time_millis() + self.f().ticks_before_run.get() * 640;
    }
    pub fn should_remove(&self) -> bool {
        return !self.f().running.get();
    }
    pub fn belongs_to(&self, owner2: &Mob) -> bool {
        return !self.f().owner.get().is_null() && self.f().owner.get().obj().equals(&owner2.obj());
    }
    pub fn get_owner(&self) -> Mob {
        match self.find::<fn(&Obj) -> Mob>(GAME_TICK_EVENT_GET_OWNER) {
            Some(found) => found(self.obj_ref()),
            None => self.game_tick_event_get_owner(),
        }
    }
    pub fn game_tick_event_get_owner(&self) -> Mob {
        return self.f().owner.get();
    }
    pub fn get_player_owner(&self) -> Player {
        return if !self.f().owner.get().is_null() && self.f().owner.get().is_player() { self.f().owner.get().cast::<Player>() } else { null() };
    }
    pub fn get_npc_owner(&self) -> Npc {
        return if !self.f().owner.get().is_null() && self.f().owner.get().is_npc() { self.f().owner.get().cast::<Npc>() } else { null() };
    }
    pub fn get_last_event_duration(&self) -> i64 {
        return self.f().last_event_duration.get();
    }
    pub fn get_delay_ticks(&self) -> i64 {
        return self.f().delay_ticks.get();
    }
    pub fn get_descriptor(&self) -> Str {
        return self.f().descriptor.get();
    }
    pub fn set_descriptor(&self, descriptor: &Str) {
        self.f().descriptor.set(descriptor.clone());
    }
    pub fn get_world(&self) -> World {
        return self.f().world.get();
    }
    pub fn get_times_ran(&self) -> i32 {
        return self.f().times_ran.get();
    }
}
