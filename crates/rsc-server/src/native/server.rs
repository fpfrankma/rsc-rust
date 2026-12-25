//! The server: what it is made of, how it starts and what a tick does.

use crate::prelude::*;

class! {
    pub Server(ServerFields): Obj, "com.openrsc.server.Server" [] {
        config: ServerConfiguration,
        packet_filter: RSCPacketFilter,
        plugin_handler: PluginHandler,
        combat_script_loader: CombatScriptLoader,
        constants: Constants,
        database: GameDatabase,
        login_executor: LoginExecutor,
        world: World,
        game_event_handler: GameEventHandler,
        game_updater: GameStateUpdater,
        game_logger: MySqlGameLogger,
        entity_handler: EntityHandler,
        achievement_system: AchievementSystem,
        player_service: IPlayerService,
        i18n_service: I18NService,
        max_item_id: i64,
        private_messages_sent: i32,
        started: i64,
        last_tick_timestamp: i64,
    }
    methods {
    }
}

macro_rules! parts {
    ($($get:ident $field:ident $type:ty;)*) => {
        impl Server {
            $(pub fn $get(&self) -> $type { self.f().$field.get() })*
        }
    };
}
parts! {
    get_config config ServerConfiguration;
    get_packet_filter packet_filter RSCPacketFilter;
    get_plugin_handler plugin_handler PluginHandler;
    get_combat_script_loader combat_script_loader CombatScriptLoader;
    get_constants constants Constants;
    get_database database GameDatabase;
    get_login_executor login_executor LoginExecutor;
    get_world world World;
    get_game_event_handler game_event_handler GameEventHandler;
    get_game_updater game_updater GameStateUpdater;
    get_game_logger game_logger MySqlGameLogger;
    get_entity_handler entity_handler EntityHandler;
    get_achievement_system achievement_system AchievementSystem;
    get_player_service player_service IPlayerService;
    get_i18n_service i18n_service I18NService;
}

/// How long things take is only measured, never used, so nothing is counted here.
macro_rules! not_counted {
    ($($name:ident($($arg:ident: $type:ty),*);)*) => {
        impl Server {
            $(pub fn $name(&self, $($arg: $type),*) {})*
        }
    };
}
not_counted! {
    add_incoming_packet_duration(opcode: i32, time: i64);
    add_outgoing_packet_duration(opcode: i32, time: i64);
    increment_incoming_packet_count(opcode: i32);
    increment_outgoing_packet_count(opcode: i32);
    increment_last_events_duration(time: i64);
    increment_last_execute_walk_to_actions_duration(time: i64);
    increment_last_incoming_packets_duration(time: i64);
    increment_last_outgoing_packets_duration(time: i64);
    increment_last_process_message_queues_duration(time: i64);
    increment_last_process_players_duration(time: i64);
    increment_last_update_clients_duration(time: i64);
}

impl Server {
    const FAILED_TICKS_BEFORE_KICK: i32 = 3;

    /// `settings` may change some of what the translated settings say. `scripts` are the classes with what happens in the
    /// world, sorted by name.
    pub fn new(settings: impl FnOnce(&ServerConfiguration), database: impl FnOnce(&Server) -> GameDatabase, scripts: Vec<Obj>) -> Self {
        Blocks::keep();
        let this = Self::create();
        let f = this.f();
        f.config.set(ServerConfiguration::new());
        settings(&f.config.get());
        f.packet_filter.set(RSCPacketFilter::new(&this));
        f.plugin_handler.set(PluginHandler::new(&this));
        f.combat_script_loader.set(CombatScriptLoader::new(&this));
        f.constants.set(Constants::new(&this));
        f.database.set(database(&this));
        f.login_executor.set(LoginExecutor::new(&this));
        f.world.set(World::new(&this));
        f.game_event_handler.set(GameEventHandler::new(&this));
        f.game_updater.set(GameStateUpdater::new(&this));
        f.game_logger.set(MySqlGameLogger::new(&this));
        f.entity_handler.set(EntityHandler::new(&this));
        f.achievement_system.set(AchievementSystem::create());
        f.player_service.set(PlayerService::new(&this.get_world(), &this.get_config(), &this.get_database()).up());
        f.i18n_service.set(I18NService::new(&this));
        MessageFilter::load_good_and_bad_words_from_disk();
        StringUtil::load_jag_good_and_bad_words_from_disk();

        PidShuffler::init_();
        this.get_entity_handler().load();
        this.get_combat_script_loader().load();
        this.get_world().load();
        this.get_plugin_handler().load(scripts);
        this.get_login_executor().start();
        f.max_item_id.set(this.get_database().query_in_use_item_ids().each().flatten().max().unwrap_or(0));
        this.get_plugin_handler().handle_plugin_3(StartupTrigger::CLASS, &null(), &Array::new(0));
        f.started.set(System::nano_time());
        f.last_tick_timestamp.set(System::nano_time());
        this
    }

    pub fn get_current_tick(&self) -> i64 {
        (self.f().last_tick_timestamp.get() - self.f().started.get()) / self.tick_nanos()
    }
    fn tick_nanos(&self) -> i64 {
        i64::from(self.get_config().f().game_tick.get()) * 1_000_000
    }
    pub fn bench(&self, run: &Runnable) -> i64 {
        run.run();
        0
    }
    pub fn increment_max_item_id(&self) -> i64 {
        self.f().max_item_id.add(1);
        self.f().max_item_id.get()
    }
    pub fn increment_private_messages_sent(&self) -> i32 {
        self.f().private_messages_sent.add(1);
        self.f().private_messages_sent.get()
    }
    pub fn get_time_until_shutdown(&self) -> i64 {
        -1
    }
    pub fn is_restarting(&self) -> bool {
        false
    }
    pub fn is_shutting_down(&self) -> bool {
        false
    }

    /// Does something for a player, who has to go after three ticks in which it went wrong.
    pub fn guard_player(&self, player: &Player, stage: &Str, work: &Runnable) {
        self.guard(player, stage.str(), || work.run());
    }
    fn guard(&self, player: &Player, stage: &str, work: impl FnOnce()) {
        let failed = s("failedTicks");
        let result = attempt(|| {
            work();
            if player.get_attribute_2::<Option<i32>>(&failed, &Some(0)).unwrap_or(0) > 0 {
                player.remove_attribute(&failed);
            }
        });
        if let Err(e) = result {
            report(stage, &e);
            let count = player.get_attribute_2::<Option<i32>>(&failed, &Some(0)).unwrap_or(0) + 1;
            player.set_attribute(&failed, &Some(count).obj());
            if count >= Self::FAILED_TICKS_BEFORE_KICK {
                player.unregister(UnregisterForcefulness::WAIT_UNTIL_COMBAT_ENDS, &cat!("Exception during ", stage));
            }
        }
    }

    /// One tick, whatever the time.
    pub fn tick(&self) {
        if let Err(e) = attempt(|| self.do_tick()) {
            report("the tick", &e);
        }
        self.f().last_tick_timestamp.add(self.tick_nanos());
        self.get_login_executor().reset_requests_this_tick();
    }
    fn do_tick(&self) {
        let (world, updater, events) = (self.get_world(), self.get_game_updater(), self.get_game_event_handler());
        events.process_non_player_events();
        updater.update_world();
        updater.process_npcs();
        for pid in PidShuffler::pidProcessingOrder().get().each() {
            let player = world.get_player(pid);
            if !player.is_null() {
                self.guard(&player, "tick processing", || player.process_tick());
            }
        }
        if self.get_current_tick() % i64::from(self.get_config().f().shuffle_pid_order_interval.get()) == 0 {
            PidShuffler::shuffle();
        }
        updater.execute_pidless_catching();
        world.process_global_message_queue();
        for player in world.get_players().each() {
            self.guard(&player, "logout processing", || player.process_logout());
        }
        for player in world.get_players().each() {
            player.send_updates();
        }
        updater.do_cleanup();
        events.cleanup_events();
        for npc in world.get_npcs().each() {
            let fight = npc.get_combat_event();
            if !fight.is_null() && !fight.is_running() && !npc.get_opponent().is_null() {
                if npc.get_skills().get_level(Skill::HITS().get().id().unwrap_or(0)) <= 0 {
                    npc.killed_by(&npc.get_opponent());
                }
                npc.reset_combat_event();
            }
        }
    }
}
