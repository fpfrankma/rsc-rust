// Translated from com.openrsc.server.event.rsc.handler.GameEventHandler by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub GameEventHandler(GameEventHandlerFields): Obj, "com.openrsc.server.event.rsc.handler.GameEventHandler" [] {
        event_store: GameTickEventStore,
        events_counts: Map<Str, Option<i32>>,
        events_durations: Map<Str, Option<i64>>,
        server: Server,
        executor: ThreadPoolExecutor,
    }
    methods {
    }
}

impl GameEventHandler {
    pub fn new(server: &Server) -> Self {
        let this = Self::create();
        this.init(server);
        this
    }
    pub fn init(&self, server: &Server) {
        self.f().event_store.set(GameTickEventStore::new());
        self.f().events_counts.set(Map::<Str, Option<i32>>::new());
        self.f().events_durations.set(Map::<Str, Option<i64>>::new());
        self.f().server.set(server.clone());
    }
    pub fn get_server(&self) -> Server {
        return self.f().server.get();
    }
    pub fn cleanup_events(&self) {
        self.f().event_store.get().get_tracked_events().for_each(|event: &GameTickEvent| {
            self.increment_counts(event);
            if event.should_remove() {
                self.f().event_store.get().remove(event);
            }
        });
        self.f().events_counts.get().clear();
        self.f().events_durations.get().clear();
    }
    pub fn process_non_player_events(&self) -> i64 {
        return self.get_server().bench(&Runnable::new({ let this = self.clone(); move || {
            let result101: Result<Flow<()>, Throwable> = attempt(|| {
                this.f().executor.get().invoke_all(&this.f().event_store.get().get_non_player_events());
                Flow::Next
            });
            match result101 {
                Ok(Flow::Next) => {}
                Ok(_) => unreachable!(),
                Err(thrown) => {
                    {
                        let e = thrown;
                    }
                }
            }
        } }));
    }
    pub fn run_player_events(&self, player: &Player) -> i64 {
        return self.get_server().bench(&Runnable::new({ let player = player.clone(); let this = self.clone(); move || { this.process_events(&player); } }));
    }
    pub fn increment_counts(&self, event: &GameTickEvent) {
        self.f().events_counts.get().put(&event.get_descriptor(), &Some(if self.f().events_counts.get().contains_key(&event.get_descriptor()) { self.f().events_counts.get().get(&event.get_descriptor()).unwrap() + 1 } else { 1 }));
        self.f().events_durations.get().put(&event.get_descriptor(), &Some(if self.f().events_durations.get().contains_key(&event.get_descriptor()) { self.f().events_durations.get().get(&event.get_descriptor()).unwrap() + event.get_last_event_duration() } else { event.get_last_event_duration() }));
    }
    pub fn process_events(&self, player: &Player) {
        let result1: Result<Flow<()>, Throwable> = attempt(|| {
            self.f().executor.get().invoke_all(&self.f().event_store.get().get_player_events(Some(player.get_username_hash())));
            Flow::Next
        });
        match result1 {
            Ok(Flow::Next) => {}
            Ok(_) => unreachable!(),
            Err(thrown) => {
                {
                    let e = thrown;
                }
            }
        }
    }
    pub fn submit(&self, r: &Runnable, descriptor: &Str) {
        self.add(&GameEventHandlerImmediateEvent1::new(self, r, &self.get_server().get_world(), descriptor));
    }
    pub fn add(&self, event: &GameTickEvent) -> bool {
        return self.f().event_store.get().add(event);
    }
    pub fn add_or_update(&self, event: &GameTickEvent) -> bool {
        return self.f().event_store.get().add_or_update(event);
    }
    pub fn has(&self, event: &GameTickEvent) -> bool {
        return self.f().event_store.get().event_is_contained(event);
    }
    pub fn get_events(&self) -> List<GameTickEvent> {
        return List::<GameTickEvent>::new_collection(&self.f().event_store.get().get_tracked_events());
    }
    pub fn get_player_events(&self, player: &Player) -> List<GameTickEvent> {
        return self.f().event_store.get().get_player_events_player(player);
    }
    pub fn remove(&self, event: &GameTickEvent) {
        self.f().event_store.get().remove(event);
    }
}

class! {
    pub GameEventHandlerImmediateEvent1(GameEventHandlerImmediateEvent1Fields): ImmediateEvent, "com.openrsc.server.event.rsc.handler.GameEventHandler$1" [] {
        outer: GameEventHandler,
        c_r: Runnable,
    }
    methods {
        SINGLE_TICK_EVENT_ACTION: fn(&Obj) = |this| GameEventHandlerImmediateEvent1::of(this).action();
    }
}

impl GameEventHandlerImmediateEvent1 {
    pub fn new(outer: &GameEventHandler, c_r: &Runnable, world: &World, descriptor: &Str) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.f().c_r.set(c_r.clone());
        this.init(world, descriptor);
        this
    }
    pub fn init(&self, world: &World, descriptor: &Str) {
        ImmediateEvent::init(self, world, descriptor);
    }
    pub fn action(&self) {
        let result1: Result<Flow<()>, Throwable> = attempt(|| {
            self.f().c_r.get().run();
            Flow::Next
        });
        match result1 {
            Ok(Flow::Next) => {}
            Ok(_) => unreachable!(),
            Err(thrown) => {
                {
                    let e = thrown;
                }
            }
        }
    }
}
