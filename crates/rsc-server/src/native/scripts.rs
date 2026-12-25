//! Running scripts: which one wants what happened, and going on with those that wait.
//!
//! The original gives each script a thread and has the tick wait for it. Here a script is a future that the tick polls.

use crate::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;

/// Something that starts scripts, such as talking to an NPC.
pub struct Trigger {
    pub class: ClassRef,
    pub on: &'static str,
    pub takes: &'static [&'static str],
    /// Whether the script wants this instead of what happens by default.
    pub block: fn(&Obj, &[Object]) -> bool,
    pub run: fn(Obj, Vec<Object>) -> Later<'static, ()>,
}

interface! { pub IPluginHandler "com.openrsc.server.plugins.handler.IPluginHandler" [] }
impl IPluginHandler {
    pub fn handle_plugin_3(&self, trigger: ClassRef, owner: &Player, data: &Array<Object>) -> bool {
        PluginHandler::of(self).handle_plugin_4(trigger, owner, data, &null())
    }
}

class! {
    pub PluginHandler(PluginHandlerFields): Obj, "com.openrsc.server.plugins.handler.PluginHandler" [IPluginHandler] {
        server: Server,
        /// For each trigger the scripts that have it, in the order of their names.
        scripts: Rc<Vec<Vec<Obj>>>,
        default_handler: Obj,
    }
    methods {
    }
}

impl PluginHandler {
    pub fn new(server: &Server) -> Self {
        let this = Self::create();
        this.f().server.set(server.clone());
        this
    }
    /// Takes over the scripts, sorted by the names of their classes.
    pub fn load(&self, scripts: Vec<Obj>) {
        let server = self.f().server.get();
        let world = server.get_world();
        let mut by_trigger: Vec<Vec<Obj>> = TRIGGERS.iter().map(|_| Vec::new()).collect();
        for script in scripts {
            if script.is::<DefaultHandler>() && self.f().default_handler.get().is_null() {
                self.f().default_handler.set(script);
                continue;
            }
            if script.is::<MiniGameInterface>() {
                world.register_mini_game(&script.up());
            }
            if script.is::<QuestInterface>() {
                world.register_quest(&script.up());
            }
            if script.is::<AbstractRegistrar>() {
                AbstractRegistrar::of(&script).init_(&server);
            }
            let wanted: Vec<usize> = (0..TRIGGERS.len()).filter(|t| script.class().is_a(TRIGGERS[*t].class)).collect();
            if wanted.is_empty() {
                continue;
            }
            if script.is::<AbstractShop>() {
                for shop in AbstractShop::of(&script).get_shops(&world).each() {
                    world.get_shops().add(&shop);
                    server.get_game_event_handler().add(&ShopRestockEvent::new(&world, &shop));
                }
            }
            for trigger in wanted {
                by_trigger[trigger].push(script.clone());
            }
        }
        self.f().scripts.set(Rc::new(by_trigger));
    }
    pub fn handle_plugin_3(&self, trigger: ClassRef, owner: &Player, data: &Array<Object>) -> bool {
        self.handle_plugin_4(trigger, owner, data, &null())
    }
    pub fn handle_plugin_4(&self, class: ClassRef, owner: &Player, data: &Array<Object>, walk_to_action: &WalkToAction) -> bool {
        let Some(at) = TRIGGERS.iter().position(|t| t.class.same(&class)) else { return false };
        // The original looks the method up by the classes of what is given, and finds none if anything is null.
        if data.len() as usize != TRIGGERS[at].takes.len() || data.each().any(|d| d.is_null()) {
            report("a script", &Throwable::new("NoSuchMethodException", &s(TRIGGERS[at].on)));
            return false;
        }
        let mut blocked = false;
        for script in self.f().scripts.get().get(at).into_iter().flatten() {
            let result = attempt(|| {
                if (TRIGGERS[at].block)(script, &data.to_vec()) {
                    blocked = true;
                    self.invoke(&TRIGGERS[at], owner, script, data, walk_to_action);
                }
            });
            if let Err(e) = result {
                report(TRIGGERS[at].on, &e);
            }
        }
        if !blocked {
            self.invoke(&TRIGGERS[at], owner, &self.f().default_handler.get(), data, walk_to_action);
        }
        blocked
    }
    fn invoke(&self, trigger: &'static Trigger, player: &Player, script: &Obj, data: &Array<Object>, walk_to_action: &WalkToAction) {
        if !script.class_or_null().is_a(trigger.class) {
            return;
        }
        let server = self.f().server.get();
        let events = server.get_game_event_handler();
        let result = attempt(|| {
            let task = PluginTask::new(&server.get_world(), player, trigger, script, data);
            let event = PluginTickEvent::new(&server.get_world(), player, &cat!(script.class().get_simple_name(), ".", trigger.on), walk_to_action, &task);
            if !player.is_null() && player.f().canceled_menu_handler.get() && events.has(&event) {
                player.f().canceled_menu_handler.set(false);
                for task in player.get_owned_plugins().each() {
                    if !task.get_script_context().get_interacting_npc().is_null() {
                        let event = task.f().event.get();
                        event.stop();
                        events.remove(&event);
                        break;
                    }
                }
            }
            events.add(&event);
        });
        if let Err(e) = result {
            report(trigger.on, &e);
        }
    }
}

thread_local! {
    /// The scripts that are going on right now. More than one if a script ends another.
    static RUNNING: RefCell<Vec<PluginTask>> = const { RefCell::new(Vec::new()) };
}

type Code = Rc<RefCell<Option<Later<'static, ()>>>>;

class! {
    pub PluginTask(PluginTaskFields): GameTickEvent, "com.openrsc.server.event.rsc.PluginTask" [] {
        data: Array<Object>,
        script: Obj,
        action: Action,
        script_context: ScriptContext,
        event: PluginTickEvent,
        code: Code,
        /// Whether it is to go on once the event is through with it.
        go: bool,
        begun: bool,
        complete: bool,
        /// Whether it still counts as a script. Once stopped it does not, even if it goes on.
        registered: bool,
        interrupted: bool,
        inside: bool,
    }
    methods {
        GAME_TICK_EVENT_RUN: fn(&Obj) = |this| PluginTask::of(this).run();
        GAME_TICK_EVENT_STOP: fn(&Obj) = |this| PluginTask::of(this).stop();
    }
}

impl PluginTask {
    fn new(world: &World, owner: &Player, trigger: &'static Trigger, script: &Obj, data: &Array<Object>) -> Self {
        let this = Self::create();
        GameTickEvent::init(&this, world, &owner.up(), 0, &null(), DuplicationStrategy::ONE_PER_MOB);
        let action = Action::get_action_from_plugin(&s(trigger.on.trim_start_matches("on")));
        if action.is_null() {
            throw_new("IllegalArgumentException", "Cannot locate action from Plugin");
        }
        this.f().data.set(data.clone());
        this.f().script.set(script.clone());
        this.f().action.set(action);
        this.f().script_context.set(ScriptContext::new(world, &this, if owner.is_null() { None } else { Some(owner.get_index()) }));
        this.f().code.set(Rc::new(RefCell::new(Some((trigger.run)(script.clone(), data.to_vec())))));
        this
    }
    /// The script that this is called from, or null.
    pub fn get_context_plugin_task() -> PluginTask {
        RUNNING.with_borrow(|r| r.last().filter(|t| t.f().registered.get()).cloned()).unwrap_or_else(null)
    }
    pub fn get_script_context(&self) -> ScriptContext {
        self.f().script_context.get()
    }
    pub fn get_plugin_tick_event(&self) -> PluginTickEvent {
        self.f().event.get()
    }
    pub fn is_initialized(&self) -> bool {
        self.f().begun.get()
    }
    pub fn run(&self) {
        if !self.f().complete.get() {
            self.reset_countdown();
            self.f().go.set(true);
        }
    }
    pub fn stop(&self) {
        GameTickEvent::game_tick_event_stop(self);
        self.f().registered.set(false);
        self.get_script_context().end_script();
        if self.f().begun.get() {
            self.f().interrupted.set(true);
            if !self.f().inside.get() {
                self.go_on();
            }
        } else {
            // Not yet begun: it never will.
            self.f().complete.set(true);
            self.f().code.get().take();
        }
    }
    /// Lets the script do what it does until it waits again or ends.
    fn go_on(&self) {
        let code = self.f().code.get();
        let Some(mut now) = code.take() else { return };
        self.f().go.set(false);
        self.f().inside.set(true);
        RUNNING.with_borrow_mut(|r| r.push(self.clone()));
        let result = attempt(|| {
            if !self.f().begun.get() {
                self.f().begun.set(true);
                self.f().registered.set(true);
                self.get_script_context().start_script(self.f().action.get(), &self.f().data.get());
            }
            go_on(&mut now)
        });
        RUNNING.with_borrow_mut(|r| r.pop());
        self.f().inside.set(false);
        match result {
            Ok(None) => {
                code.replace(Some(now));
            }
            other => {
                if let Err(e) = other {
                    abandon(now);
                    if !e.is_a("PluginInterruptedException") {
                        report(self.get_descriptor().str(), &e);
                    }
                }
                self.f().complete.set(true);
                GameTickEvent::game_tick_event_stop(self);
                self.f().registered.set(false);
                self.get_script_context().end_script();
            }
        }
    }
    pub fn pause<'a>(&'a self, ticks: i32) -> Later<'a, ()> {
        Box::pin(async move {
            self.set_delay_ticks(i64::from(ticks));
            if !self.f().interrupted.get() {
                pause().await;
            }
            if self.f().interrupted.get() {
                throw_new("PluginInterruptedException", "pause() was interrupted");
            }
        })
    }
}

class! {
    pub PluginTickEvent(PluginTickEventFields): GameTickEvent, "com.openrsc.server.event.rsc.PluginTickEvent" [] {
        task: PluginTask,
        walk_to_action: WalkToAction,
        plugin_name: Str,
    }
    methods {
        GAME_TICK_EVENT_RUN: fn(&Obj) = |this| PluginTickEvent::of(this).run();
        GAME_TICK_EVENT_STOP: fn(&Obj) = |this| PluginTickEvent::of(this).stop();
    }
}

impl PluginTickEvent {
    fn new(world: &World, owner: &Player, name: &Str, walk_to_action: &WalkToAction, task: &PluginTask) -> Self {
        let this = Self::create();
        GameTickEvent::init(&this, world, &owner.up(), 0, name, DuplicationStrategy::ONE_PER_MOB);
        this.f().walk_to_action.set(walk_to_action.clone());
        this.f().task.set(task.clone());
        this.f().plugin_name.set(name.clone());
        task.f().event.set(this.clone());
        task.set_descriptor(&cat!(name, "-Task"));
        this
    }
    pub fn get_plugin_name(&self) -> Str {
        self.f().plugin_name.get()
    }
    pub fn get_plugin_task(&self) -> PluginTask {
        self.f().task.get()
    }
    pub fn run(&self) {
        let (task, action) = (self.f().task.get(), self.f().walk_to_action.get());
        if !action.is_null() && !action.same(&self.get_player_owner().get_last_executed_walk_to_action()) && !task.is_initialized() {
            self.stop();
            return;
        }
        task.do_run();
        if task.f().go.get() {
            task.go_on();
        }
        if task.f().complete.get() {
            self.stop();
        }
    }
    pub fn stop(&self) {
        GameTickEvent::game_tick_event_stop(self);
        self.f().task.get().stop();
    }
}

/// Fills the combat scripts in, which the original finds by looking through its classes.
pub fn load_combat_scripts(loader: &CombatScriptLoader) {
    for script in combat_scripts() {
        let name = script.class().get_name();
        if script.is::<CombatScript>() {
            loader.f().combat_scripts.get().put(&name, &script.up());
        }
        if script.is::<OnCombatStartScript>() {
            loader.f().combat_start_scripts.get().put(&name, &script.up());
        }
        if script.is::<CombatAggroScript>() {
            loader.f().combat_aggro_scripts.get().put(&name, &script.up());
        }
        if script.is::<CombatSideEffectScript>() {
            loader.f().combat_side_effect_scripts.get().put(&name, &script.up());
        }
    }
}

thread_local! {
    static PROBLEMS: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

/// Notes something that the original would have written to its log.
pub fn report(where_: &str, what: &Throwable) {
    PROBLEMS.with_borrow_mut(|p| p.push(format!("{where_}: {}", what.text().str())));
}

/// What was noted since the last time.
pub fn problems() -> Vec<String> {
    PROBLEMS.take()
}
