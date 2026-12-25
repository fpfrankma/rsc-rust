// Translated from com.openrsc.server.event.rsc.GameStateEvent by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub GameStateEvent(GameStateEventFields): GameTickEvent, "com.openrsc.server.event.rsc.GameStateEvent" [] {
        state_waiting_for_notify: i32,
        state_ended: i32,
        state_cleanup: i32,
        event_state: i32,
        tasks: Map<Option<i32>, GameStateEventStateEventTask>,
    }
    methods {
        GAME_TICK_EVENT_RUN: fn(&Obj) = |this| GameStateEvent::of(this).run();
        GAME_TICK_EVENT_STOP: fn(&Obj) = |this| GameStateEvent::of(this).game_state_event_stop();
    }
}

impl GameStateEvent {
    pub fn init(&self, world: &World, owner: &Mob, init_tick_delay: i32, descriptor: &Str) {
        GameTickEvent::init(self, world, owner, init_tick_delay as i64, descriptor, DuplicationStrategy::ALLOW_MULTIPLE);
        self.f().state_waiting_for_notify.set(-1);
        self.f().state_ended.set(-2);
        self.f().state_cleanup.set(-3);
        self.f().event_state.set(0);
        self.f().tasks.set(Map::<Option<i32>, GameStateEventStateEventTask>::new());
        self.init_();
    }
    pub fn init_(&self) {
        match self.find::<fn(&Obj)>(GAME_STATE_EVENT_INIT_) {
            Some(found) => found(self.obj_ref()),
            None => missing("event.rsc.GameStateEvent.init()"),
        }
    }
    pub fn run(&self) {
        if self.get_state() == -1 {
            return;
        } else if self.get_state() == -2 {
            self.stop();
            return;
        }
        let result: GameStateEventStateEventContext = self.action();
        if result.is_null() {
            self.stop();
        } else {
            self.set_state(result.get_state());
            self.set_delay_ticks(result.get_delay() as i64);
            if result.get_delay() == 0 {
                self.run();
            }
        }
    }
    pub fn stop(&self) {
        match self.find::<fn(&Obj)>(GAME_TICK_EVENT_STOP) {
            Some(found) => found(self.obj_ref()),
            None => self.game_state_event_stop(),
        }
    }
    pub fn game_state_event_stop(&self) {
        GameTickEvent::game_tick_event_stop(self);
        if self.has_state(-3) {
            self.set_state(-3);
            self.action();
        }
    }
    pub fn has_state(&self, state: i32) -> bool {
        return self.f().tasks.get().contains_key(&Some(state));
    }
    pub fn action(&self) -> GameStateEventStateEventContext {
        return self.action_1(self.get_state());
    }
    pub fn action_1(&self, state: i32) -> GameStateEventStateEventContext {
        let mut result: GameStateEventStateEventContext = null();
        let result1: Result<Flow<GameStateEventStateEventContext>, Throwable> = attempt(|| {
            result = self.f().tasks.get().get(&Some(state)).call();
            Flow::Next
        });
        match result1 {
            Ok(Flow::Next) => {}
            Ok(_) => unreachable!(),
            Err(thrown) => {
                {
                    let a = thrown;
                }
            }
        }
        return result.clone();
    }
    pub fn add_state(&self, state: i32, block: &Callable<GameStateEventStateEventContext>) {
        if state < 0 {
            return;
        }
        self.add_state_internal(state, block);
    }
    pub fn add_state_internal(&self, state: i32, block: &Callable<GameStateEventStateEventContext>) {
        self.f().tasks.get().put(&Some(state), &GameStateEventStateEventTask1::new(self, block));
    }
    pub fn invoke_next_state(&self, delay: i32) -> GameStateEventStateEventContext {
        return self.invoke(self.get_state() + 1, delay);
    }
    pub fn invoke(&self, state: i32, delay: i32) -> GameStateEventStateEventContext {
        return GameStateEventStateEventContext::new(self, state, delay);
    }
    pub fn get_state(&self) -> i32 {
        return self.f().event_state.get();
    }
    pub fn set_state(&self, state: i32) {
        if state < 0 && (state != -3 && state != -2 && state != -1) {
            return;
        }
        self.f().event_state.set(state);
    }
}

class! {
    pub GameStateEventStateEventContext(GameStateEventStateEventContextFields): Obj, "com.openrsc.server.event.rsc.GameStateEvent$StateEventContext" [] {
        delay: i32,
        state: i32,
        outer: GameStateEvent,
    }
    methods {
    }
}

impl GameStateEventStateEventContext {
    pub fn new(outer: &GameStateEvent, state: i32, delay: i32) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.init(state, delay);
        this
    }
    pub fn init(&self, state: i32, delay: i32) {
        self.f().delay.set(delay);
        self.f().state.set(state);
    }
    pub fn get_delay(&self) -> i32 {
        return self.f().delay.get();
    }
    pub fn get_state(&self) -> i32 {
        return self.f().state.get();
    }
}

class! {
    pub GameStateEventStateEventTask(GameStateEventStateEventTaskFields): Obj, "com.openrsc.server.event.rsc.GameStateEvent$StateEventTask" [] {
        outer: GameStateEvent,
    }
    methods {
    }
}

impl GameStateEventStateEventTask {
    pub fn init(&self) {
    }
    pub fn call(&self) -> GameStateEventStateEventContext {
        match self.find::<fn(&Obj) -> GameStateEventStateEventContext>(GAME_STATE_EVENT_STATE_EVENT_TASK_CALL) {
            Some(found) => found(self.obj_ref()),
            None => missing("event.rsc.GameStateEvent.StateEventTask.call()"),
        }
    }
}

class! {
    pub GameStateEventStateEventTask1(GameStateEventStateEventTask1Fields): GameStateEventStateEventTask, "com.openrsc.server.event.rsc.GameStateEvent$1" [] {
        outer: GameStateEvent,
        c_block: Callable<GameStateEventStateEventContext>,
    }
    methods {
        GAME_STATE_EVENT_STATE_EVENT_TASK_CALL: fn(&Obj) -> GameStateEventStateEventContext = |this| GameStateEventStateEventTask1::of(this).call();
    }
}

impl GameStateEventStateEventTask1 {
    pub fn new(outer: &GameStateEvent, c_block: &Callable<GameStateEventStateEventContext>) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.f().c_block.set(c_block.clone());
        this.init();
        this
    }
    pub fn init(&self) {
self.up::<GameStateEventStateEventTask>().f().outer.set(self.f().outer.get().up());
        GameStateEventStateEventTask::init(self);
    }
    pub fn call(&self) -> GameStateEventStateEventContext {
        let result1: Result<Flow<GameStateEventStateEventContext>, Throwable> = attempt(|| {
            return Flow::Return(self.f().c_block.get().call());
            Flow::Next
        });
        match result1 {
            Ok(Flow::Next) => {}
            Ok(Flow::Return(value)) => {
                return value;
            }
            Ok(_) => unreachable!(),
            Err(thrown) => {
                {
                    let a = thrown;
                }
            }
        }
        return null();
    }
}
