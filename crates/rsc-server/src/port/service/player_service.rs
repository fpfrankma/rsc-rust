// Translated from com.openrsc.server.service.PlayerService by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub PlayerService(PlayerServiceFields): Obj, "com.openrsc.server.service.PlayerService" [IPlayerService] {
        database: GameDatabase,
        world: World,
        configuration: ServerConfiguration,
    }
    methods {
        I_PLAYER_SERVICE_LOAD_PLAYER: fn(&Obj, &LoginRequest) -> Player = |this, rq| PlayerService::of(this).load_player(rq);
        I_PLAYER_SERVICE_SAVE_PLAYER: fn(&Obj, &Player) -> bool = |this, player| PlayerService::of(this).save_player(player);
        I_PLAYER_SERVICE_SAVE_PLAYER_CACHE: fn(&Obj, &Player) = |this, player| PlayerService::of(this).save_player_cache(player);
        I_PLAYER_SERVICE_SAVE_PLAYER_MAX_SKILL: fn(&Obj, i32, i32, i32) = |this, player_id, skill_id, level| PlayerService::of(this).save_player_max_skill(player_id, skill_id, level);
        I_PLAYER_SERVICE_SAVE_PLAYER_EXP_CAPPED: fn(&Obj, i32, i32, i64) = |this, player_id, skill_id, date_capped| PlayerService::of(this).save_player_exp_capped(player_id, skill_id, date_capped);
    }
}

impl PlayerService {
    pub fn new(world: &World, configuration: &ServerConfiguration, database: &GameDatabase) -> Self {
        let this = Self::create();
        this.init(world, configuration, database);
        this
    }
    pub fn init(&self, world: &World, configuration: &ServerConfiguration, database: &GameDatabase) {
        self.f().world.set(world.clone());
        self.f().configuration.set(configuration.clone());
        self.f().database.set(database.clone());
    }
    pub fn load_player(&self, rq: &LoginRequest) -> Player {
        let result1: Result<Flow<Player>, Throwable> = attempt(|| {
            let loaded: Player = Player::new(&self.f().world.get(), rq);
            self.f().database.get().atomically(&Runnable::new({ let loaded = loaded.clone(); let this = self.clone(); move || {
                this.load_player_data(&loaded);
                this.load_player_skills(&loaded);
                this.load_player_last_recovery_change_request(&loaded);
                this.load_player_equipment(&loaded);
                this.load_player_inventory(&loaded);
                this.load_player_bank(&loaded);
                this.load_player_bank_presets(&loaded);
                this.load_player_social(&loaded);
                this.load_player_quests(&loaded);
                this.load_player_cache(&loaded);
                this.load_player_last_spell_cast(&loaded);
                this.load_player_npc_kills(&loaded);
            } }));
            self.load_player_language(&loaded);
            PlayerService::update_unlocked_player_skins(&loaded);
            loaded.get_settings().set_privacy_setting(PlayerSettings::PRIVACY_HIDE_ONLINE_STATUS, 0_i8);
            return Flow::Return(loaded.clone());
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
                    let ex = thrown;
                    return null();
                }
            }
        }
        unreachable!()
    }
    pub fn save_player(&self, player: &Player) -> bool {
        let result1: Result<Flow<bool>, Throwable> = attempt(|| {
            if !self.f().database.get().player_exists(player.get_database_id()) {
                return Flow::Return(player.check_and_increment_save_attempts());
            }
            let real_success: bool = self.f().database.get().atomically(&Runnable::new({ let player = player.clone(); let this = self.clone(); move || {
                this.save_player_bank_presets(&player);
                this.save_player_inventory(&player);
                this.save_player_equipment(&player);
                this.save_player_bank(&player);
                this.save_player_quests(&player);
                this.save_player_cast_time(&player);
                this.save_player_cache(&player);
                this.save_player_npc_kills(&player);
                this.save_player_data(&player);
                this.save_player_skills(&player);
                this.save_player_social(&player);
            } }));
            if real_success {
                if !player.get_username_change_pending().is_null() {
                    player.get_username_change_pending().do_change_username();
                }
                player.reset_save_attempts();
            }
            return Flow::Return(real_success);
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
                    let ex = thrown;
                    if !player.is_null() {
                        return player.check_and_increment_save_attempts();
                    } else {
                        return false;
                    }
                }
            }
        }
        unreachable!()
    }
    pub fn load_player_cache(&self, player: &Player) {
        let player_cache: Array<PlayerCache> = self.f().database.get().query_load_player_cache(player);
        for cache in player_cache.each() {
            let identifier: i32 = cache.f().type_.get();
            let key: Str = cache.f().key.get();
            match identifier {
                0 => {
                    player.get_cache().put(&key, &Integer::parse_int(&cache.f().value.get()).obj());
                }
                1 => {
                    player.get_cache().put(&key, &cache.f().value.get().obj());
                }
                2 => {
                    player.get_cache().put(&key, &Boolean::parse_boolean(&cache.f().value.get()).obj());
                }
                3 => {
                    player.get_cache().put(&key, &Long::parse_long(&cache.f().value.get()).obj());
                }
                _ => {}
            }
        }
    }
    pub fn load_player_data(&self, player: &Player) {
        let player_data: PlayerData = self.f().database.get().query_load_player_data(player);
        player.set_owner(player_data.f().player_id.get());
        player.set_database_id(player_data.f().player_id.get());
        player.set_group_id(player_data.f().group_id.get());
        player.set_username(&player_data.f().username.get());
        player.set_former_name(&player_data.f().former_name.get());
        player.set_combat_style((player_data.f().combat_style.get() as i8) as i32);
        player.set_last_login(player_data.f().login_date.get());
        player.set_last_ip(&player_data.f().login_ip.get());
        player.set_initial_location(&Point::new(player_data.f().x_location.get(), player_data.f().y_location.get()));
        player.set_next_region_load();
        player.set_fatigue(player_data.f().fatigue.get());
        player.set_kills(player_data.f().kills.get());
        player.set_deaths(player_data.f().deaths.get());
        player.set_npc_kills(player_data.f().npc_kills.get());
        player.set_quest_points(player_data.f().quest_points.get());
        player.get_settings().set_privacy_setting(PlayerSettings::PRIVACY_BLOCK_CHAT_MESSAGES, player_data.f().block_chat.get());
        player.get_settings().set_privacy_setting(PlayerSettings::PRIVACY_BLOCK_PRIVATE_MESSAGES, player_data.f().block_private.get());
        player.get_settings().set_privacy_setting(PlayerSettings::PRIVACY_BLOCK_TRADE_REQUESTS, player_data.f().block_trade.get());
        player.get_settings().set_privacy_setting(PlayerSettings::PRIVACY_BLOCK_DUEL_REQUESTS, player_data.f().block_duel.get());
        player.get_settings().set_game_setting(PlayerSettings::GAME_SETTING_AUTO_CAMERA, player_data.f().camera_auto.get());
        player.get_settings().set_game_setting(PlayerSettings::GAME_SETTING_MOUSE_BUTTONS, player_data.f().one_mouse.get());
        player.get_settings().set_game_setting(PlayerSettings::GAME_SETTING_SOUND_EFFECTS, player_data.f().sound_off.get());
        let mut pa: PlayerAppearance = PlayerAppearance::new(player_data.f().hair_colour.get(), player_data.f().top_colour.get(), player_data.f().trouser_colour.get(), player_data.f().skin_colour.get(), player_data.f().head_sprite.get(), player_data.f().body_sprite.get());
        if !pa.is_valid(player) {
            pa = PlayerAppearance::new(0, 0, 0, 0, 1, 2);
        }
        player.get_settings().set_appearance(&pa);
        player.set_male(player_data.f().male.get());
        player.set_worn_items(&player.get_settings().get_appearance().get_sprites());
    }
    pub fn load_player_inventory(&self, player: &Player) {
        let inv_items: Array<PlayerInventory> = self.f().database.get().query_load_player_inv_items(player.get_database_id());
        let inv: Inventory = Inventory::new(player, &inv_items);
        player.get_carried_items().set_inventory(&inv);
    }
    pub fn load_player_equipment(&self, player: &Player) {
        player.get_carried_items().set_equipment(&Equipment::new(player));
    }
    pub fn load_player_bank(&self, player: &Player) {
        let bank_items: Array<PlayerBank> = self.f().database.get().query_load_player_bank_items(player.get_database_id());
        let bank: Bank = Bank::new(player);
        {
            let mut i: i32 = 0;
            while i < bank_items.len() {
                bank.get_items().add(&Item::new_long_itemstatus(bank_items.at(i).f().item_id.get(), &bank_items.at(i).f().item_status.get()));
                i += 1;
            }
        }
        player.set_bank(&bank);
    }
    pub fn load_player_bank_presets(&self, player: &Player) {
        return;
    }
    pub fn load_player_social(&self, player: &Player) {
        player.get_social().add_friends(&self.f().database.get().query_load_player_friends(player));
        player.get_social().add_ignore(&self.f().database.get().query_load_player_ignored(player));
    }
    pub fn load_player_quests(&self, player: &Player) {
        let quests: Array<PlayerQuest> = self.f().database.get().query_load_player_quests(player);
        for quest in quests.each() {
            player.set_quest_stage(quest.f().quest_id.get(), quest.f().stage.get());
        }
        player.set_quest_points(player.calculate_quest_points());
    }
    pub fn load_player_last_spell_cast(&self, player: &Player) {
        let result1: Result<Flow<()>, Throwable> = attempt(|| {
            player.set_cast_timer_1(player.get_cache().get_long(&s("last_spell_cast")));
            Flow::Next
        });
        match result1 {
            Ok(Flow::Next) => {}
            Ok(_) => unreachable!(),
            Err(thrown) => {
                {
                    let t = thrown;
                    player.set_cast_timer();
                }
            }
        }
    }
    pub fn load_player_npc_kills(&self, player: &Player) {
        let kills: Array<PlayerNpcKills> = self.f().database.get().query_load_player_npc_kills(player);
        for kill in kills.each() {
            let key: i32 = kill.f().npc_id.get();
            let value: i32 = kill.f().kill_count.get();
            player.get_kill_cache().put(&Some(key), &Some(value));
        }
    }
    pub fn load_player_skills(&self, player: &Player) {
        let exp: Array<PlayerExperience> = self.f().database.get().query_load_player_experience(player.get_database_id());
        player.get_skills().load_exp(&exp);
        player.get_skills().load_levels(&self.f().database.get().query_load_player_skills(player, false));
        let result1: Result<Flow<()>, Throwable> = attempt(|| {
            player.get_skills().load_max_levels(&self.f().database.get().query_load_player_skills(player, true));
            Flow::Next
        });
        match result1 {
            Ok(Flow::Next) => {}
            Ok(_) => unreachable!(),
            Err(thrown) => {
                if thrown.is_a("NoSuchElementException") {
                    let e = thrown;
                    let lvls: Array<PlayerSkills> = player.get_skills().as_levels(&exp);
                    player.get_skills().load_max_levels(&lvls);
                    self.f().database.get().query_initialize_max_stats(player.get_database_id());
                    self.f().database.get().query_save_player_max_skills(player.get_database_id(), &lvls);
                } else { throw(thrown) }
            }
        }
        player.get_skills().load_exp_capped(&self.f().database.get().query_load_player_experience_capped(player.get_database_id()));
    }
    pub fn load_player_last_recovery_change_request(&self, player: &Player) {
        let mut date_set: i64 = 0;
        let recovery_changes: Array<PlayerRecoveryQuestions> = self.f().database.get().query_player_recovery_changes(player);
        for recovery_change in recovery_changes.each() {
            date_set = i64::max(date_set, recovery_change.f().date_set.get());
        }
        player.set_last_recovery_change_request(date_set);
    }
    pub fn save_player_data(&self, player: &Player) {
        self.f().database.get().query_save_player_data(player);
    }
    pub fn save_player_inventory(&self, player: &Player) {
        self.f().database.get().save_player_inventory(player);
    }
    pub fn save_player_equipment(&self, player: &Player) {
        self.f().database.get().query_save_player_equipped(player);
    }
    pub fn save_player_bank(&self, player: &Player) {
        self.f().database.get().save_player_bank(player);
    }
    pub fn save_player_bank_presets(&self, player: &Player) {
        self.f().database.get().query_save_player_bank_presets(player);
    }
    pub fn save_player_social(&self, player: &Player) {
        self.f().database.get().query_save_player_friends(player);
        self.f().database.get().query_save_player_ignored(player);
    }
    pub fn save_player_quests(&self, player: &Player) {
        self.f().database.get().query_save_player_quests(player);
    }
    pub fn save_player_cache(&self, player: &Player) {
        player.get_cache().store_string_long(&s("last_spell_cast"), player.get_cast_timer());
        let desert_heat_event: DesertHeatEvent = player.get_attribute_2(&s("Desert Heat"), &null::<DesertHeatEvent>());
        if !desert_heat_event.is_null() {
            if desert_heat_event.f().desert_heat_counter.get() > 0 {
                player.get_cache().store_string_long(&s("desert_heat_counter"), desert_heat_event.f().desert_heat_counter.get() as i64);
            }
        }
        self.f().database.get().query_save_player_cache(player);
    }
    pub fn save_player_npc_kills(&self, player: &Player) {
        if player.get_kill_cache_updated() {
            self.f().database.get().query_save_player_npc_kills(player);
            player.set_kill_cache_updated(false);
        }
    }
    pub fn save_player_skills(&self, player: &Player) {
        self.f().database.get().query_save_player_skills(player);
        self.f().database.get().query_save_player_experience(player);
    }
    pub fn save_player_max_skill(&self, player_id: i32, skill_id: i32, level: i32) {
        self.f().database.get().query_save_player_max_skill(player_id, skill_id, level);
    }
    pub fn save_player_exp_capped(&self, player_id: i32, skill_id: i32, date_capped: i64) {
        self.f().database.get().query_save_player_exp_capped(player_id, skill_id, date_capped);
    }
    pub fn save_player_cast_time(&self, player: &Player) {
        player.get_cache().store_string_long(&s("last_spell_cast"), player.get_cast_timer());
    }
    pub fn load_player_language(&self, player: &Player) {
        let result1: Result<Flow<()>, Throwable> = attempt(|| {
            player.set_preferred_language(PreferredLanguage::get_by_locale_name(&player.get_cache().get_string(&s("preferredLanguage"))));
            Flow::Next
        });
        match result1 {
            Ok(Flow::Next) => {}
            Ok(_) => unreachable!(),
            Err(thrown) => {
                if thrown.is_a("NoSuchElementException") {
                    let ex = thrown;
                    player.set_preferred_language(PreferredLanguage::NONE_SET);
                } else { throw(thrown) }
            }
        }
    }
    pub fn update_unlocked_player_skins(player: &Player) {
        let unlocked_player_skin_colours: Array<bool> = arr!([true, true, true, true, true, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false, false]);
        if player.get_quest_stage(ServerConstantsQuests::PEELING_THE_ONION) == -1 {
            unlocked_player_skin_colours.set(35, true);
            unlocked_player_skin_colours.set(37, true);
            unlocked_player_skin_colours.set(38, true);
            unlocked_player_skin_colours.set(40, true);
        }
        player.set_unlocked_skin_colours(&unlocked_player_skin_colours);
    }
}
