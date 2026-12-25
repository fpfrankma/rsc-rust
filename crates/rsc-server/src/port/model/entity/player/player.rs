// Translated from com.openrsc.server.model.entity.player.Player by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Player(PlayerFields): Mob, "com.openrsc.server.model.entity.player.Player" [] {
        kitten_activity_threshold: i32,
        private_message_queue: List<PrivateMessage>,
        player_settings: PlayerSettings,
        social: Social,
        duel: Duel,
        unregister_event: DelayedEvent,
        throwing_event: ThrowingEvent,
        charge_event: DelayedEvent,
        sleeping: bool,
        activity: i32,
        kills: i32,
        open_pk_points: i64,
        npc_kills: i32,
        deaths: i32,
        walk_to_action: WalkToAction,
        last_executed_walk_to_action: WalkToAction,
        trade: Trade,
        party: Party,
        max_fatigue: i32,
        member_message: Str,
        kill_cache: Map<Option<i32>, Option<i32>>,
        kill_cache_updated: bool,
        quest_stages: Map<Option<i32>, Option<i32>>,
        iron_man_mode: i32,
        iron_man_restriction: i32,
        click: i32,
        cannon_event: FireCannonEvent,
        last_save_time: i64,
        appearance_id: i32,
        known_players_appearance_i_ds: Map<Option<i64>, Option<i32>>,
        last_command: i64,
        local_players: Set<Player>,
        local_npcs: Set<Npc>,
        local_objects: Set<GameObject>,
        local_wall_objects: Set<GameObject>,
        local_ground_items: Set<GroundItem>,
        locations_to_clear: List<Point>,
        current_ip: Str,
        incorrect_sleep_tries: i32,
        question_option: i32,
        owned_plugins: List<PluginTask>,
        last_exchange_time: i64,
        client_version: i32,
        preferred_icon: i32,
        deny_all_logout_requests: bool,
        speak_tongues: bool,
        client_limitations: ClientLimitations,
        preferred_language: PreferredLanguage,
        queued_sleepword: PrerenderedSleepword,
        queued_sleepword_sender: Player,
        save_attempts: i32,
        scenery_morph: i32,
        desert_heat_event: DesertHeatEvent,
        canceled_menu_handler: bool,
        last_tile_clicked: Point,
        uuid: Uuid,
        known_players_count: i32,
        known_player_pids: Array<i32>,
        known_player_appearance_ids: Array<i32>,
        carried_items: Shared<CarriedItems>,
        cache: Cache,
        incoming_packets: List<Packet>,
        outgoing_packets: List<Packet>,
        active_packets: List<Option<i32>>,
        last_cast: i64,
        prayers: Prayers,
        bank: Bank,
        changing_appearance: bool,
        combat_style: i32,
        current_login: i64,
        prayer_drain_event: PrayerDrainEvent,
        prayer_state_points: i32,
        fatigue: i32,
        sleep_state_fatigue: i32,
        group_id: i32,
        in_bank: bool,
        channel: Channel,
        last_antidote: i64,
        poison_protection_time: i32,
        last_ip: Str,
        last_login: i64,
        last_recovery_change_request: i64,
        last_client_activity: i64,
        last_report: i64,
        last_spell_cast: i64,
        last_skull_event: i64,
        last_charge_event: i64,
        logged_in: bool,
        male_gender: bool,
        batch: Batch,
        menu: Menu,
        menu_handler: MenuOptionListener,
        owner: i32,
        quest_points: i32,
        range_event: RangeEvent,
        requires_offer_update: bool,
        shop: Shop,
        skull_event: DelayedEvent,
        sleepword: Str,
        prerendered_sleepword_index: i32,
        suspicious_player: bool,
        username: Str,
        former_name: Str,
        username_change_pending: UsernameChange,
        username_hash: i64,
        worn_items: Array<i32>,
        session_start: i64,
        changing_recovery: bool,
        changing_details: bool,
        unlocked_skin_colours: Array<bool>,
        unregister_request: UnregisterRequest,
        multi_ended_early: bool,
        tracked_damage_from_mob: Map<Uuid, Pair<Option<i32>, Option<i32>>>,
        interacting_npc: Npc,
        last_npc_killed_id: i32,
        is_saving: bool,
        is_logging_out: bool,
    }
    methods {
        MOB_CHECK_ATTACK: fn(&Obj, &Mob, bool) -> bool = |this, mob, missile| Player::of(this).check_attack(mob, missile);
        MOB_RESET_COMBAT_EVENT: fn(&Obj) = |this| Player::of(this).reset_combat_event();
        MOB_EQUALS: fn(&Obj, &Object) -> bool = |this, o| Player::of(this).equals(o);
        EQUALS: fn(&Obj, &Object) -> bool = |this, o| Player::of(this).equals(o);
        MOB_GET_COMBAT_STYLE: fn(&Obj) -> i32 = |this| Player::of(this).get_combat_style();
        MOB_SET_COMBAT_STYLE: fn(&Obj, i32) = |this, style| Player::of(this).set_combat_style(style);
        MOB_GET_ARMOUR_POINTS: fn(&Obj) -> i32 = |this| Player::of(this).get_armour_points();
        MOB_GET_WEAPON_AIM_POINTS: fn(&Obj) -> i32 = |this| Player::of(this).get_weapon_aim_points();
        MOB_GET_WEAPON_POWER_POINTS: fn(&Obj) -> i32 = |this| Player::of(this).get_weapon_power_points();
        MOB_KILLED_BY: fn(&Obj, &Mob) = |this, mob| Player::of(this).killed_by(mob);
        MOB_UPDATE_POSITION: fn(&Obj) = |this| Player::of(this).update_position();
        MOB_RESET_RANGE: fn(&Obj) = |this| Player::of(this).reset_range();
        MOB_SET_LOCATION_2: fn(&Obj, &Point, bool) = |this, point, teleported| Player::of(this).set_location_2(point, teleported);
        TO_STRING: fn(&Obj) -> Str = |this| Player::of(this).to_string();
        ENTITY_IS_INVISIBLE_TO: fn(&Obj, &Entity) -> bool = |this, observer| Player::of(this).is_invisible_to(observer);
        MOB_STATE_IS_INVISIBLE: fn(&Obj) -> bool = |this| Player::of(this).state_is_invisible();
        MOB_STATE_IS_INVULNERABLE: fn(&Obj) -> bool = |this| Player::of(this).state_is_invulnerable();
        MOB_GET_UUID: fn(&Obj) -> Uuid = |this| Player::of(this).get_uuid();
    }
}

impl Player {
    pub fn new(world: &World, request: &LoginRequest) -> Self {
        let this = Self::create();
        this.init(world, request);
        this
    }
    pub fn init(&self, world: &World, request: &LoginRequest) {
        Mob::init(self, world, EntityEntityType::PLAYER);
        self.f().kitten_activity_threshold.set(50);
        self.f().private_message_queue.set(List::<PrivateMessage>::new());
        self.f().charge_event.set(null());
        self.f().sleeping.set(false);
        self.f().activity.set(0);
        self.f().kills.set(0);
        self.f().open_pk_points.set(0);
        self.f().npc_kills.set(0);
        self.f().deaths.set(0);
        self.f().max_fatigue.set(150000);
        self.f().member_message.set(s("This feature is only available for members only"));
        self.f().kill_cache.set(Map::<Option<i32>, Option<i32>>::new());
        self.f().kill_cache_updated.set(false);
        self.f().quest_stages.set(Map::<Option<i32>, Option<i32>>::new());
        self.f().iron_man_mode.set(IronmanMode::None.id());
        self.f().iron_man_restriction.set(1);
        self.f().click.set(-1);
        self.f().cannon_event.set(null());
        self.f().last_save_time.set(System::current_time_millis());
        self.f().known_players_appearance_i_ds.set(Map::<Option<i64>, Option<i32>>::new());
        self.f().local_players.set(Set::<Player>::new());
        self.f().local_npcs.set(Set::<Npc>::new());
        self.f().local_objects.set(Set::<GameObject>::new());
        self.f().local_wall_objects.set(Set::<GameObject>::new());
        self.f().local_ground_items.set(Set::<GroundItem>::new());
        self.f().locations_to_clear.set(List::<Point>::new());
        self.f().current_ip.set(s("0.0.0.0"));
        self.f().incorrect_sleep_tries.set(0);
        self.f().owned_plugins.set(Collections::synchronized_list(&List::<PluginTask>::new()));
        self.f().last_exchange_time.set(System::current_time_millis());
        self.f().client_version.set(0);
        self.f().preferred_icon.set(-1);
        self.f().deny_all_logout_requests.set(false);
        self.f().speak_tongues.set(false);
        self.f().preferred_language.set(PreferredLanguage::NONE_SET);
        self.f().queued_sleepword.set(null());
        self.f().queued_sleepword_sender.set(null());
        self.f().save_attempts.set(0);
        self.f().scenery_morph.set(-1);
        self.f().desert_heat_event.set(null());
        self.f().canceled_menu_handler.set(false);
        self.f().last_tile_clicked.set(null());
        self.f().known_players_count.set(0);
        self.f().known_player_pids.set(Array::<i32>::new(500));
        self.f().known_player_appearance_ids.set(Array::<i32>::new(500));
        self.f().carried_items.set(Shared::<CarriedItems>::new());
        self.f().cache.set(Cache::new());
        self.f().incoming_packets.set(List::<Packet>::new());
        self.f().outgoing_packets.set(List::<Packet>::new());
        self.f().active_packets.set(List::<Option<i32>>::new());
        self.f().last_cast.set(System::current_time_millis());
        self.f().changing_appearance.set(false);
        self.f().combat_style.set(0);
        self.f().current_login.set(0);
        self.f().prayer_state_points.set(0);
        self.f().fatigue.set(0);
        self.f().sleep_state_fatigue.set(0);
        self.f().group_id.set(Group::DEFAULT_GROUP);
        self.f().in_bank.set(false);
        self.f().last_antidote.set(0);
        self.f().poison_protection_time.set(0);
        self.f().last_ip.set(s("0.0.0.0"));
        self.f().last_login.set(0);
        self.f().last_recovery_change_request.set(0);
        self.f().last_client_activity.set(System::current_time_millis());
        self.f().last_report.set(0);
        self.f().last_spell_cast.set(0);
        self.f().last_skull_event.set(0);
        self.f().last_charge_event.set(0);
        self.f().logged_in.set(false);
        self.f().menu_handler.set(null());
        self.f().owner.set(1);
        self.f().quest_points.set(0);
        self.f().requires_offer_update.set(false);
        self.f().shop.set(null());
        self.f().skull_event.set(null());
        self.f().username_change_pending.set(null());
        self.f().worn_items.set(Array::<i32>::new(12));
        self.f().changing_recovery.set(false);
        self.f().changing_details.set(false);
        self.f().unregister_request.set(null());
        self.f().multi_ended_early.set(false);
        self.f().tracked_damage_from_mob.set(Map::<Uuid, Pair<Option<i32>, Option<i32>>>::new());
        self.f().interacting_npc.set(null());
        self.f().last_npc_killed_id.set(-1);
        self.f().is_saving.set(false);
        self.f().is_logging_out.set(false);
        self.f().username_hash.set(DataConversions::username_to_hash(&request.get_username()));
        self.f().username.set(DataConversions::hash_to_username(self.f().username_hash.get()));
        self.f().session_start.set(System::current_time_millis());
        self.f().channel.set(request.get_channel());
        self.f().current_ip.set(request.get_channel().remote_address().cast::<InetSocketAddress>().get_address().get_host_address());
        self.f().client_version.set(request.get_client_version());
        self.f().current_login.set(System::current_time_millis());
        self.set_busy(true);
        self.f().carried_items.get().set(&CarriedItems::new(self));
        self.f().trade.set(Trade::new(self));
        self.f().duel.set(Duel::new(self));
        self.f().player_settings.set(PlayerSettings::new(self));
        self.f().social.set(Social::new(self));
        self.f().prayers.set(Prayers::new(self));
        self.f().uuid.set(Uuid::new_long_long(0, self.f().username_hash.get()));
    }
    pub fn new_world_long(world: &World, hash: i64) -> Self {
        let this = Self::create();
        this.init_world_long(world, hash);
        this
    }
    pub fn init_world_long(&self, world: &World, hash: i64) {
        Mob::init(self, world, EntityEntityType::PLAYER);
        self.f().kitten_activity_threshold.set(50);
        self.f().private_message_queue.set(List::<PrivateMessage>::new());
        self.f().charge_event.set(null());
        self.f().sleeping.set(false);
        self.f().activity.set(0);
        self.f().kills.set(0);
        self.f().open_pk_points.set(0);
        self.f().npc_kills.set(0);
        self.f().deaths.set(0);
        self.f().max_fatigue.set(150000);
        self.f().member_message.set(s("This feature is only available for members only"));
        self.f().kill_cache.set(Map::<Option<i32>, Option<i32>>::new());
        self.f().kill_cache_updated.set(false);
        self.f().quest_stages.set(Map::<Option<i32>, Option<i32>>::new());
        self.f().iron_man_mode.set(IronmanMode::None.id());
        self.f().iron_man_restriction.set(1);
        self.f().click.set(-1);
        self.f().cannon_event.set(null());
        self.f().last_save_time.set(System::current_time_millis());
        self.f().known_players_appearance_i_ds.set(Map::<Option<i64>, Option<i32>>::new());
        self.f().local_players.set(Set::<Player>::new());
        self.f().local_npcs.set(Set::<Npc>::new());
        self.f().local_objects.set(Set::<GameObject>::new());
        self.f().local_wall_objects.set(Set::<GameObject>::new());
        self.f().local_ground_items.set(Set::<GroundItem>::new());
        self.f().locations_to_clear.set(List::<Point>::new());
        self.f().current_ip.set(s("0.0.0.0"));
        self.f().incorrect_sleep_tries.set(0);
        self.f().owned_plugins.set(Collections::synchronized_list(&List::<PluginTask>::new()));
        self.f().last_exchange_time.set(System::current_time_millis());
        self.f().client_version.set(0);
        self.f().preferred_icon.set(-1);
        self.f().deny_all_logout_requests.set(false);
        self.f().speak_tongues.set(false);
        self.f().preferred_language.set(PreferredLanguage::NONE_SET);
        self.f().queued_sleepword.set(null());
        self.f().queued_sleepword_sender.set(null());
        self.f().save_attempts.set(0);
        self.f().scenery_morph.set(-1);
        self.f().desert_heat_event.set(null());
        self.f().canceled_menu_handler.set(false);
        self.f().last_tile_clicked.set(null());
        self.f().known_players_count.set(0);
        self.f().known_player_pids.set(Array::<i32>::new(500));
        self.f().known_player_appearance_ids.set(Array::<i32>::new(500));
        self.f().carried_items.set(Shared::<CarriedItems>::new());
        self.f().cache.set(Cache::new());
        self.f().incoming_packets.set(List::<Packet>::new());
        self.f().outgoing_packets.set(List::<Packet>::new());
        self.f().active_packets.set(List::<Option<i32>>::new());
        self.f().last_cast.set(System::current_time_millis());
        self.f().changing_appearance.set(false);
        self.f().combat_style.set(0);
        self.f().current_login.set(0);
        self.f().prayer_state_points.set(0);
        self.f().fatigue.set(0);
        self.f().sleep_state_fatigue.set(0);
        self.f().group_id.set(Group::DEFAULT_GROUP);
        self.f().in_bank.set(false);
        self.f().last_antidote.set(0);
        self.f().poison_protection_time.set(0);
        self.f().last_ip.set(s("0.0.0.0"));
        self.f().last_login.set(0);
        self.f().last_recovery_change_request.set(0);
        self.f().last_client_activity.set(System::current_time_millis());
        self.f().last_report.set(0);
        self.f().last_spell_cast.set(0);
        self.f().last_skull_event.set(0);
        self.f().last_charge_event.set(0);
        self.f().logged_in.set(false);
        self.f().menu_handler.set(null());
        self.f().owner.set(1);
        self.f().quest_points.set(0);
        self.f().requires_offer_update.set(false);
        self.f().shop.set(null());
        self.f().skull_event.set(null());
        self.f().username_change_pending.set(null());
        self.f().worn_items.set(Array::<i32>::new(12));
        self.f().changing_recovery.set(false);
        self.f().changing_details.set(false);
        self.f().unregister_request.set(null());
        self.f().multi_ended_early.set(false);
        self.f().tracked_damage_from_mob.set(Map::<Uuid, Pair<Option<i32>, Option<i32>>>::new());
        self.f().interacting_npc.set(null());
        self.f().last_npc_killed_id.set(-1);
        self.f().is_saving.set(false);
        self.f().is_logging_out.set(false);
        self.f().username_hash.set(hash);
        self.f().username.set(DataConversions::hash_to_username(self.f().username_hash.get()));
        self.f().session_start.set(System::current_time_millis());
        self.f().carried_items.get().set(&CarriedItems::new(self));
        self.get_carried_items().set_equipment(&Equipment::new(self));
        self.get_carried_items().set_inventory(&Inventory::new(self, &Array::<PlayerInventory>::new(0)));
        self.f().trade.set(Trade::new(self));
        self.f().duel.set(Duel::new(self));
        self.f().player_settings.set(PlayerSettings::new(self));
        self.f().social.set(Social::new(self));
        self.f().prayers.set(Prayers::new(self));
        self.f().uuid.set(Uuid::new_long_long(0, self.f().username_hash.get()));
    }
    pub fn get_iron_man(&self) -> i32 {
        return self.f().iron_man_mode.get();
    }
    pub fn get_iron_man_restriction(&self) -> i32 {
        return self.f().iron_man_restriction.get();
    }
    pub fn set_pk_mode(&self, is_pk: i32) {
        self.get_cache().set(&s("pk_mode"), is_pk);
    }
    pub fn get_pk_mode(&self) -> i32 {
        return if self.get_cache().has_key(&s("pk_mode")) { self.get_cache().get_int(&s("pk_mode")) } else { 0 };
    }
    pub fn set_pk_changes(&self, changes_left: i32) {
        self.get_cache().set(&s("pk_changes_left"), changes_left);
    }
    pub fn get_pk_changes(&self) -> i32 {
        let mut changes_left: i32 = 0;
        if !self.get_cache().has_key(&s("pk_changes_left")) {
            changes_left = 0;
        } else {
            changes_left = self.get_cache().get_int(&s("pk_changes_left"));
        }
        return changes_left;
    }
    pub fn set_hide_online(&self, hide_online: i8) {
        self.get_cache().set(&s("setting_hide_online"), hide_online as i32);
    }
    pub fn get_show_receipts(&self) -> bool {
        return if self.get_cache().has_key(&s("show_receipts")) { self.get_cache().get_boolean(&s("show_receipts")).unwrap() } else { false };
    }
    pub fn reset_cannon_event(&self) {
        if !self.f().cannon_event.get().is_null() {
            self.f().cannon_event.get().stop();
            self.f().cannon_event.set(null());
        }
    }
    pub fn is_cannon_event_active(&self) -> bool {
        return !self.f().cannon_event.get().is_null();
    }
    pub fn set_cannon_event(&self, event: &FireCannonEvent) {
        self.f().cannon_event.set(event.clone());
    }
    pub fn get_last_save_time(&self) -> i64 {
        return self.f().last_save_time.get();
    }
    pub fn set_last_save_time(&self, save: i64) {
        self.f().last_save_time.set(save);
    }
    pub fn get_appearance_id(&self) -> i32 {
        return self.f().appearance_id.get();
    }
    pub fn inc_appearance_id(&self) {
        self.f().appearance_id.add(1);
    }
    pub fn get_last_command(&self) -> i64 {
        return self.f().last_command.get();
    }
    pub fn get_last_tile_clicked(&self) -> Point {
        return self.f().last_tile_clicked.get();
    }
    pub fn set_last_tile_clicked(&self, last_tile_clicked: &Point) {
        self.f().last_tile_clicked.set(last_tile_clicked.clone());
    }
    pub fn set_next_region_load(&self) {
        let x: i32 = self.get_location().get_x();
        let y: i32 = self.get_location().get_y();
        let plane_width: i32 = 2304;
        let plane_height: i32 = 1776;
        let lx: i32 = x + plane_width;
        let ly: i32 = y + plane_height;
        let sectionx: i32 = (lx + 24) / 48;
        let sectiony: i32 = (ly + 24) / 48;
        self.set_attribute(&s("midpointRegion"), &Point::new(sectionx * 48 - plane_width, sectiony * 48 - plane_height).obj());
    }
    pub fn requires_appearance_update_for(&self, player: &Player) -> bool {
        for entry in self.f().known_players_appearance_i_ds.get().entry_set().each() {
            if entry.get_key().unwrap() == player.get_username_hash() {
                if entry.get_value().unwrap() != player.get_appearance_id() {
                    self.f().known_players_appearance_i_ds.get().put(&Some(player.get_username_hash()), &Some(player.get_appearance_id()));
                    return true;
                }
                return false;
            }
        }
        self.f().known_players_appearance_i_ds.get().put(&Some(player.get_username_hash()), &Some(player.get_appearance_id()));
        return true;
    }
    pub fn get_known_player_appearance_i_ds(&self) -> Map<Option<i64>, Option<i32>> {
        return self.f().known_players_appearance_i_ds.get();
    }
    pub fn write(&self, o: &Packet) {
        if !self.f().channel.get().is_null() && self.f().channel.get().is_open() && self.is_logged_in() {
            {
                self.f().outgoing_packets.get().add(o);
            }
        }
    }
    pub fn get_local_npcs(&self) -> Set<Npc> {
        return self.f().local_npcs.get();
    }
    pub fn get_local_wall_objects(&self) -> Set<GameObject> {
        return self.f().local_wall_objects.get();
    }
    pub fn get_local_game_objects(&self) -> Set<GameObject> {
        return self.f().local_objects.get();
    }
    pub fn get_local_players(&self) -> Set<Player> {
        return self.f().local_players.get();
    }
    pub fn get_local_ground_items(&self) -> Set<GroundItem> {
        return self.f().local_ground_items.get();
    }
    pub fn get_locations_to_clear(&self) -> List<Point> {
        return self.f().locations_to_clear.get();
    }
    pub fn accessing_bank(&self) -> bool {
        return self.f().in_bank.get();
    }
    pub fn accessing_shop(&self) -> bool {
        return !self.f().shop.get().is_null();
    }
    pub fn get_next_private_message(&self) -> PrivateMessage {
        return self.f().private_message_queue.get().poll();
    }
    pub fn add_skull(&self, time_left: i64) {
        if self.f().skull_event.get().is_null() {
            self.f().skull_event.set(PlayerDelayedEvent1::new(self, &self.get_world(), self, time_left, &s("Player Add Skull")).up());
            self.get_world().get_server().get_game_event_handler().add(&self.f().skull_event.get());
            self.get_update_flags().set_appearance_changed(true);
        }
    }
    pub fn remove_charge(&self) {
        if self.f().charge_event.get().is_null() {
            return;
        }
        self.f().charge_event.get().stop();
        self.f().charge_event.set(null());
        self.f().cache.get().remove(&s("charge_remaining"));
    }
    pub fn add_charge(&self, time_left: i64) {
        if !self.f().charge_event.get().is_null() {
            self.f().charge_event.get().reset_countdown();
            return;
        }
        self.f().charge_event.set(PlayerDelayedEvent2::new(self, &self.get_world(), self, time_left, &s("Charge Spell Removal")).up());
        self.get_world().get_server().get_game_event_handler().add(&self.f().charge_event.get());
    }
    pub fn is_saving(&self) -> bool {
        return self.f().is_saving.get();
    }
    pub fn set_saving(&self, saving: bool) {
        self.f().is_saving.set(saving);
    }
    pub fn is_logging_out(&self) -> bool {
        return self.f().is_logging_out.get();
    }
    pub fn set_logging_out(&self, logging_out: bool) {
        self.f().is_logging_out.set(logging_out);
    }
    pub fn unset_channel(&self) {
        self.f().channel.set(null());
    }
    pub fn close(&self) {
        let channel: Channel = self.get_channel();
        if !channel.is_null() && channel.is_open() {
            channel.close();
        }
    }
    pub fn can_logout(&self) -> bool {
        if !self.f().menu_handler.get().is_null() {
            return true;
        }
        if self.f().deny_all_logout_requests.get() && System::current_time_millis() - self.get_last_client_activity() < 30000 {
            return false;
        }
        if self.in_combat() || self.get_duel().is_duel_active() {
            return false;
        }
        return !self.is_busy() && self.has_satisfied_cooldown();
    }
    pub fn has_satisfied_cooldown(&self) -> bool {
        return (System::current_time_millis() - self.get_last_client_activity() > 30000 || System::current_time_millis() - self.get_combat_timer() > 10000) && System::current_time_millis() - self.get_attribute_2(&s("last_shot"), &Some(0_i64)).unwrap() > 10000 && System::current_time_millis() - self.get_last_exchange_time() > 3000;
    }
    pub fn can_report(&self) -> bool {
        return self.is_player_mod() || System::current_time_millis() - self.f().last_report.get() > 60000;
    }
    pub fn cast_timer(&self, allow_rapid: bool) -> bool {
        let hold_timer: i32 = if allow_rapid { 0 } else { 1900 };
        return System::current_time_millis() - self.f().last_spell_cast.get() > (hold_timer as i64);
    }
    pub fn add_owned_plugin(&self, plugin: &PluginTask) -> bool {
        return self.f().owned_plugins.get().add(plugin);
    }
    pub fn remove_owned_plugin(&self, plugin: &PluginTask) -> bool {
        return self.f().owned_plugins.get().remove(plugin);
    }
    pub fn get_owned_plugins(&self) -> List<PluginTask> {
        return self.f().owned_plugins.get();
    }
    pub fn interrupt_plugins(&self) {
        let result1: Result<Flow<()>, Throwable> = attempt(|| {
            for owned_plugin in self.f().owned_plugins.get().each() {
                owned_plugin.get_script_context().set_interrupted(Some(true));
                let npc: Npc = owned_plugin.get_script_context().get_interacting_npc();
                if !npc.is_null() {
                    npc.set_busy(false);
                }
            }
            Flow::Next
        });
        match result1 {
            Ok(Flow::Next) => {}
            Ok(_) => unreachable!(),
            Err(thrown) => {
                if thrown.is_a("ConcurrentModificationException") {
                    let e = thrown;
                } else { throw(thrown) }
            }
        }
    }
    pub fn check_attack(&self, mob: &Mob, missile: bool) -> bool {
        if mob.is_player() {
            let victim: Player = mob.cast::<Player>();
            if self.in_combat() && self.get_duel().is_duel_active() && (victim.in_combat() && victim.get_duel().is_duel_active()) {
                let opponent: Player = self.get_opponent().cast::<Player>();
                if victim.obj().equals(&opponent.obj()) {
                    return true;
                }
            }
            if !missile {
                if !mob.cast::<Player>().can_be_reattacked() {
                    return false;
                }
            }
            {
                let my_wild_lvl: i32 = self.get_location().wilderness_level();
                let victim_wild_lvl: i32 = victim.get_location().wilderness_level();
                if my_wild_lvl < 1 || victim_wild_lvl < 1 {
                    self.message(&s("You can't attack other players here. Move to the wilderness"));
                    return false;
                }
                let comb_diff: i32 = i32::abs(self.get_combat_level() - victim.get_combat_level());
                if comb_diff > my_wild_lvl {
                    self.message(&cat!("You can only attack players within ", my_wild_lvl, " levels of your own here"));
                    self.message(&s("Move further into the wilderness for less restrictions"));
                    return false;
                }
                if comb_diff > victim_wild_lvl {
                    self.message(&cat!("You can only attack players within ", victim_wild_lvl, " levels of your own here"));
                    self.message(&s("Move further into the wilderness for less restrictions"));
                    return false;
                }
            }
            if victim.is_invulnerable_to(self) || victim.is_invisible_to(self) {
                self.message(&s("You are not allowed to attack that person"));
                return false;
            }
            return true;
        } else if mob.is_npc() {
            let victim: Npc = mob.cast::<Npc>();
            if !victim.get_def().is_attackable() {
                self.set_suspicious_player(true, &s("NPC isn't attackable"));
                return false;
            }
            return true;
        }
        return true;
    }
    pub fn reset_combat_event(&self) {
        if self.in_combat() {
            Mob::mob_reset_combat_event(self);
        }
    }
    pub fn unregister(&self, force: UnregisterForcefulness, reason: &Str) {
        if self.is_unregistering() || self.has_unregister_request() {
            return;
        }
        self.set_unregister_request(&UnregisterRequest::new(self, force, reason));
    }
    pub fn update_total_played(&self) {
        if self.f().cache.get().has_key(&s("total_played")) {
            let old_total: i64 = self.f().cache.get().get_long(&s("total_played"));
            let new_total: i64 = old_total + self.get_session_play();
            self.f().cache.get().store_string_long(&s("total_played"), new_total);
        } else {
            self.f().cache.get().store_string_long(&s("total_played"), self.get_session_play());
        }
        self.f().session_start.set(System::current_time_millis());
    }
    pub fn get_session_play(&self) -> i64 {
        return System::current_time_millis() - self.f().session_start.get();
    }
    pub fn update_skull_remaining(&self) {
        if self.get_cache().get_long(&s("skull_remaining")) <= 0 || self.get_cache().has_key(&s("skull_remaining")) && !self.is_skulled() {
            self.f().cache.get().remove(&s("skull_remaining"));
        } else if self.get_skull_time() - System::current_time_millis() > 0 {
            self.f().cache.get().store_string_long(&s("skull_remaining"), self.get_skull_time() - System::current_time_millis());
        }
    }
    pub fn update_charge_remaining(&self) {
        if self.get_cache().get_long(&s("charge_remaining")) <= 0 || self.get_cache().has_key(&s("charge_remaining")) && !self.is_charged() {
            self.f().cache.get().remove(&s("charge_remaining"));
        } else if self.get_charge_time() - System::current_time_millis() > 0 {
            self.f().cache.get().store_string_long(&s("charge_remaining"), self.get_charge_time() - System::current_time_millis());
        }
    }
    pub fn update_cache_timers_for_logout(&self) {
        self.update_total_played();
        if self.is_skulled() {
            self.update_skull_remaining();
        }
        if self.is_charged() {
            self.update_charge_remaining();
        }
        self.get_cache().store_string_long(&s("last_spell_cast"), self.f().last_spell_cast.get());
    }
    pub fn alert_queued_sleepword_cancelled_by_logout(&self) {
        if !self.f().queued_sleepword.get().is_null() {
            let result1: Result<Flow<()>, Throwable> = attempt(|| {
                self.f().queued_sleepword_sender.get().player_server_message(MessageType::QUEST, &cat!(self.get_username(), " logged out!!"));
                Flow::Next
            });
            match result1 {
                Ok(Flow::Next) => {}
                Ok(_) => unreachable!(),
                Err(thrown) => {
                    {
                        let ex = thrown;
                    }
                }
            }
        }
    }
    pub fn equals(&self, o: &Object) -> bool {
        if o.is::<Player>() {
            let player: Player = o.cast::<Player>();
            return self.f().username_hash.get() == player.get_username_hash();
        }
        return false;
    }
    pub fn check_equipment(&self) {
        let iterator: Iter<Item> = self.get_carried_items().get_inventory().iterator();
        {
            let mut slot: i32 = 0;
            while iterator.has_next() {
                let item: Item = iterator.next();
                if item.is_wielded() {
                    let required_level: i32 = item.get_def(&self.get_world()).get_required_level();
                    let required_skill_index: i32 = item.get_def(&self.get_world()).get_required_skill_index();
                    let item_lower: Str = item.get_def(&self.get_world()).get_name().to_lower_case();
                    let mut optional_level: Optional<Option<i32>> = Optional::<Option<i32>>::empty();
                    let mut optional_skill_index: Optional<Option<i32>> = Optional::<Option<i32>>::empty();
                    let mut un_wield: bool = false;
                    let bypass: bool = item_lower.starts_with(&s("poisoned")) && (item_lower.ends_with(&s("throwing dart")) || item_lower.ends_with(&s("throwing knife")) || item_lower.ends_with(&s("spear")));
                    if item_lower.ends_with(&s("spear")) || item_lower.ends_with(&s("throwing knife")) {
                        optional_level = Optional::of(&Some(if required_level <= 10 { required_level } else { required_level + 5 }));
                        optional_skill_index = Optional::of(&Skill::ATTACK().get().id());
                    }
                    if item.get_catalog_id() == ItemId::STAFF_OF_IBAN.id() {
                        optional_level = Optional::of(&Some(required_level));
                        optional_skill_index = Optional::of(&Skill::ATTACK().get().id());
                    }
                    if item_lower.contains(&s("battlestaff")) {
                        optional_level = Optional::of(&Some(required_level));
                        optional_skill_index = Optional::of(&Skill::ATTACK().get().id());
                    }
                    if self.get_skills().get_max_stat(required_skill_index) < required_level {
                        if !bypass {
                            self.message(&s("You are not a high enough level to use this item"));
                            self.message(&cat!("You need to have a ", self.get_world().get_server().get_constants().get_skills().get_skill_name(required_skill_index), " level of ", required_level));
                            un_wield = true;
                        }
                    }
                    if optional_skill_index.is_present() && self.get_skills().get_max_stat(optional_skill_index.get().unwrap()) < optional_level.get().unwrap() {
                        if !bypass {
                            self.message(&s("You are not a high enough level to use this item"));
                            self.message(&cat!("You need to have a ", self.get_world().get_server().get_constants().get_skills().get_skill_name(optional_skill_index.get().unwrap()), " level of ", optional_level.get()));
                            un_wield = true;
                        }
                    }
                    if un_wield {
                        let type_: UnequipRequestRequestType = UnequipRequestRequestType::FROM_INVENTORY;
                        self.get_carried_items().get_equipment().unequip_item(&UnequipRequest::new_4(self, &item, type_, Some(true)));
                    }
                }
                slot += 1;
            }
        }
    }
    pub fn get_bank(&self) -> Bank {
        return self.f().bank.get();
    }
    pub fn set_bank(&self, b: &Bank) {
        self.f().bank.set(b.clone());
    }
    pub fn get_cache(&self) -> Cache {
        return self.f().cache.get();
    }
    pub fn get_kill_cache(&self) -> Map<Option<i32>, Option<i32>> {
        return self.f().kill_cache.get();
    }
    pub fn get_kill_cache_updated(&self) -> bool {
        return self.f().kill_cache_updated.get();
    }
    pub fn set_kill_cache_updated(&self, value: bool) {
        self.f().kill_cache_updated.set(value);
    }
    pub fn get_cast_timer(&self) -> i64 {
        return self.f().last_spell_cast.get();
    }
    pub fn get_combat_style(&self) -> i32 {
        return self.f().combat_style.get();
    }
    pub fn set_combat_style(&self, style: i32) {
        self.f().combat_style.set(style);
        ActionSender::send_combat_style(self);
    }
    pub fn get_current_ip(&self) -> Str {
        return self.f().current_ip.get();
    }
    pub fn get_current_login(&self) -> i64 {
        return self.f().current_login.get();
    }
    pub fn get_days_since_last_login(&self) -> i32 {
        let now: i64 = Calendar::get_instance().get_time_in_millis() / 1000;
        return ((now - self.f().last_login.get()) / 86400) as i32;
    }
    pub fn set_last_recovery_change_request(&self, l: i64) {
        self.f().last_recovery_change_request.set(l);
    }
    pub fn get_days_since_last_recovery_change_request(&self) -> i32 {
        let now: i64 = Calendar::get_instance().get_time_in_millis() / 1000;
        return ((now - self.f().last_recovery_change_request.get()) / 86400) as i32;
    }
    pub fn get_fatigue(&self) -> i32 {
        return self.f().fatigue.get();
        unreachable!()
    }
    pub fn set_fatigue(&self, fatigue: i32) {
        self.f().fatigue.set(fatigue);
        ActionSender::send_fatigue(self);
    }
    pub fn get_incorrect_sleep_times(&self) -> i32 {
        return self.f().incorrect_sleep_tries.get();
    }
    pub fn get_last_ip(&self) -> Str {
        return self.f().last_ip.get();
    }
    pub fn set_last_ip(&self, ip: &Str) {
        self.f().last_ip.set(ip.clone());
    }
    pub fn get_last_login(&self) -> i64 {
        return self.f().last_login.get();
    }
    pub fn set_last_login(&self, l: i64) {
        self.f().last_login.set(l);
    }
    pub fn get_last_client_activity(&self) -> i64 {
        return self.f().last_client_activity.get();
    }
    pub fn get_batch(&self) -> Batch {
        return self.f().batch.get();
    }
    pub fn set_batch(&self, batch: &Batch) {
        self.f().batch.set(batch.clone());
    }
    pub fn get_menu(&self) -> Menu {
        return self.f().menu.get();
    }
    pub fn set_menu(&self, menu: &Menu) {
        self.reset_menu_handler();
        self.f().menu.set(menu.clone());
    }
    pub fn get_menu_handler(&self) -> MenuOptionListener {
        return self.f().menu_handler.get();
    }
    pub fn set_menu_handler(&self, menu_handler: &MenuOptionListener) {
        self.reset_menu_handler();
        menu_handler.set_owner(self);
        self.f().menu_handler.set(menu_handler.clone());
    }
    pub fn get_minutes_mute_left(&self) -> i32 {
        let now: i64 = System::current_time_millis();
        return ((self.get_mute_expires() - now) / 60000) as i32;
    }
    pub fn get_mute_expires(&self) -> i64 {
        if self.get_cache().has_key(&s("mute_expires")) {
            return self.get_cache().get_long(&s("mute_expires"));
        } else {
            return 0;
        }
        unreachable!()
    }
    pub fn set_mute_expires(&self, l: i64) {
        self.get_cache().store_string_long(&s("mute_expires"), l);
        self.get_cache().store_string_long(&s("global_mute"), l);
    }
    pub fn is_shadow_muted(&self) -> bool {
        if self.get_cache().has_key(&s("shadow_mute")) {
            return self.get_cache().get_boolean(&s("shadow_mute")).unwrap();
        } else {
            return false;
        }
        unreachable!()
    }
    pub fn get_option(&self) -> i32 {
        return self.f().question_option.get();
    }
    pub fn set_option(&self, option: i32) {
        self.f().question_option.set(option);
        if self.f().question_option.get() == -1 {
            self.f().menu_handler.set(null());
        }
    }
    pub fn get_quest_points(&self) -> i32 {
        return self.f().quest_points.get();
    }
    pub fn set_quest_points(&self, quest_points: i32) {
        self.f().quest_points.set(quest_points);
    }
    pub fn calculate_quest_points(&self) -> i32 {
        let mut qps: i32 = 0;
        for quest in self.get_world().get_quests().each() {
            if self.get_quest_stage(quest.get_quest_id()) < 0 {
                qps += quest.get_quest_points();
            }
        }
        self.set_quest_points(qps);
        return qps;
    }
    pub fn get_quest_stage(&self, id: i32) -> i32 {
        if self.get_quest_stages().contains_key(&Some(id)) {
            return self.get_quest_stages().get(&Some(id)).unwrap();
        }
        return 0;
    }
    pub fn get_quest_stage_questinterface(&self, q: &QuestInterface) -> i32 {
        if self.get_quest_stages().contains_key(&Some(q.get_quest_id())) {
            return self.get_quest_stages().get(&Some(q.get_quest_id())).unwrap();
        }
        return 0;
    }
    pub fn get_range_equip(&self) -> i32 {
        {
            for item in self.get_carried_items().get_inventory().get_items().each() {
                let weapon_id: i32 = item.get_catalog_id();
                if item.is_wielded() && (RangeUtils::is_crossbow(weapon_id) || RangeUtils::is_bow(weapon_id)) {
                    return item.get_catalog_id();
                }
            }
        }
        return -1;
    }
    pub fn get_throwing_equip(&self) -> i32 {
        {
            for item in self.get_carried_items().get_inventory().get_items().each() {
                if item.is_wielded() && (DataConversions::in_array(&Formulae::throwingIDs().get(), self.get_equipped_weapon_id()) && item.get_def(&self.get_world()).get_wield_position() == 4) {
                    return item.get_catalog_id();
                }
            }
        }
        return -1;
    }
    pub fn set_range_event(&self, event: &RangeEvent) {
        self.f().range_event.set(event.clone());
    }
    pub fn set_throwing_event(&self, event: &ThrowingEvent) {
        self.f().throwing_event.set(event.clone());
    }
    pub fn get_staff_name(&self) -> Str {
        return cat!(Group::get_staff_prefix(&self.get_world(), self.get_group_id()), self.get_username());
    }
    pub fn get_channel(&self) -> Channel {
        return self.f().channel.get();
    }
    pub fn get_shop(&self) -> Shop {
        return self.f().shop.get();
    }
    pub fn get_skull_time(&self) -> i64 {
        if self.is_skulled() && self.get_skull_type() == 1 {
            return self.f().skull_event.get().time_till_next_run();
        }
        return 0;
    }
    pub fn get_charge_time(&self) -> i64 {
        if self.is_charged() {
            return self.f().charge_event.get().time_till_next_run();
        }
        return 0;
    }
    pub fn get_sleepword(&self) -> Str {
        return self.f().sleepword.get();
    }
    pub fn get_prerendered_sleepword_index(&self) -> i32 {
        return self.f().prerendered_sleepword_index.get();
    }
    pub fn set_sleepword_string(&self, sleepword: &Str) {
        self.f().sleepword.set(sleepword.clone());
    }
    pub fn set_sleepword(&self, sleepword_index: i32) {
        self.f().prerendered_sleepword_index.set(sleepword_index);
    }
    pub fn get_spell_wait(&self) -> i32 {
        return i32::max((((1900 - (System::current_time_millis() - self.f().last_spell_cast.get())) as f64) / 1000.0) as i32, 1);
    }
    pub fn has_no_trade_confirm(&self) -> bool {
        return self.has_no_trade_confirm_1(0);
    }
    pub fn has_no_trade_confirm_1(&self, at_least_minutes: i32) -> bool {
        return System::current_time_millis() - self.get_no_trade_confirm_time() < i64::max(0_i64, 5_i64 - (at_least_minutes as i64)) * 60000;
    }
    pub fn get_no_trade_confirm_time(&self) -> i64 {
        if self.get_cache().has_key(&s("last_noconfirm")) {
            return self.get_cache().get_long(&s("last_noconfirm"));
        }
        return 0;
    }
    pub fn get_username(&self) -> Str {
        return self.f().username.get();
    }
    pub fn get_former_name(&self) -> Str {
        return self.f().former_name.get();
    }
    pub fn set_username(&self, username: &Str) {
        self.f().username.set(username.clone());
    }
    pub fn set_former_name(&self, former_name: &Str) {
        self.f().former_name.set(former_name.clone());
    }
    pub fn get_username_hash(&self) -> i64 {
        if !self.get_attribute_2(&s("fakeuser"), &null::<Object>()).is_null() {
            return DataConversions::username_to_hash(&self.get_attribute_2(&s("fakeuser"), &null::<Str>()));
        }
        return self.f().username_hash.get();
    }
    pub fn get_armour_points(&self) -> i32 {
        return i32::max(self.get_carried_items().get_equipment().get_armour(), 1);
    }
    pub fn get_weapon_aim_points(&self) -> i32 {
        return i32::max(self.get_carried_items().get_equipment().get_weapon_aim(), 1);
    }
    pub fn get_weapon_power_points(&self) -> i32 {
        return i32::max(self.get_carried_items().get_equipment().get_weapon_power(), 1);
    }
    pub fn get_prayer_points(&self) -> i32 {
        return i32::max(self.get_carried_items().get_equipment().get_prayer(), 1);
    }
    pub fn get_magic_points(&self) -> i32 {
        return i32::max(self.get_carried_items().get_equipment().get_magic(), 1);
    }
    pub fn get_hiding_points(&self) -> i32 {
        return 1;
    }
    pub fn get_worn_items(&self) -> Array<i32> {
        return self.f().worn_items.get();
    }
    pub fn set_worn_items(&self, worn: &Array<i32>) {
        self.f().worn_items.set(worn.clone());
        self.get_update_flags().set_appearance_changed(true);
    }
    pub fn get_prayer_state_points(&self) -> i32 {
        return self.f().prayer_state_points.get();
    }
    pub fn set_prayer_state_points(&self, prayer_state_points: i32) {
        self.f().prayer_state_points.set(prayer_state_points);
    }
    pub fn handle_wakeup(&self) {
        self.f().fatigue.set(self.f().sleep_state_fatigue.get());
        ActionSender::send_fatigue(self);
    }
    pub fn inc_quest_exp(&self, i: i32, amount: i32, use_fatigue: bool) {
        let mut applied_amount: i32 = amount;
        applied_amount = Math::round(self.get_experience_multiplier(i) * (amount as f64)) as i32;
        if self.is_experience_frozen() {
            ActionSender::send_message(self, &cat!("You passed on ", applied_amount / 4, " ", self.get_world().get_server().get_constants().get_skills().get_skill(i).get_long_name(), " experience because your exp is frozen."));
            return;
        }
        self.inc_exp_4(i, amount, use_fatigue, true);
    }
    pub fn get_experience_multiplier(&self, skill: i32) -> f64 {
        let mut multiplier: f64 = 1.0;
        let skill_i_ds: Array<i32> = arr!([Skill::ATTACK().get().id().unwrap(), Skill::DEFENSE().get().id().unwrap(), Skill::STRENGTH().get().id().unwrap(), Skill::HITS().get().id().unwrap(), Skill::RANGED().get().id().unwrap(), Skill::PRAYGOOD().get().id().unwrap(), Skill::PRAYEVIL().get().id().unwrap(), Skill::PRAYER().get().id().unwrap(), Skill::GOODMAGIC().get().id().unwrap(), Skill::EVILMAGIC().get().id().unwrap(), Skill::MAGIC().get().id().unwrap()]);
        if !DataConversions::in_array(&skill_i_ds, skill) {
            multiplier = self.get_config().f().skilling_exp_rate.get();
        } else {
            multiplier = self.get_config().f().combat_exp_rate.get();
        }
        if self.get_location().in_wilderness() && !self.get_location().in_bounds(220, 108, 225, 111) {
            multiplier += self.get_config().f().wilderness_boost.get();
            if self.is_skulled() {
                multiplier += self.get_config().f().skull_boost.get();
            }
        }
        return multiplier;
    }
    pub fn inc_exp_ints_int_boolean(&self, skill_dist: &Array<i32>, skill_xp: i32, use_fatigue: bool) {
        if use_fatigue && self.f().fatigue.get() >= 150000 {
            for i in 0..4 {
                ActionSender::send_message(self, &s("@gre@You are too tired to gain experience, get some rest!"));
            }
        } else {
            let mut xp: i32 = 0;
            {
                let mut i: i32 = 0;
                while i < skill_dist.len() {
                    'step1: {
                        xp = skill_xp * skill_dist.at(i);
                        if xp == 0 {
                            break 'step1;
                        }
                        self.inc_exp_4(i, xp, use_fatigue, false);
                    }
                    i += 1;
                }
            }
        }
    }
    pub fn inc_exp(&self, skill: i32, orig_skill_xp: i32, use_fatigue: bool) {
        self.inc_exp_4(skill, orig_skill_xp, use_fatigue, false);
    }
    pub fn inc_exp_4(&self, skill: i32, orig_skill_xp: i32, use_fatigue: bool, from_quest: bool) {
        if self.is_experience_frozen() {
            ActionSender::send_message(self, &s("You can not gain experience right now!"));
            return;
        }
        let mut skill_xp: i32 = orig_skill_xp;
        let mut doubled_xp: bool = false;
        if use_fatigue && !from_quest && Functions::in_array_object_objects(&skill.obj(), &arr!([Skill::HERBLAW().get().id().obj(), Skill::CRAFTING().get().id().obj(), Skill::FLETCHING().get().id().obj(), Skill::SMITHING().get().id().obj(), Skill::RUNECRAFT().get().id().obj(), Skill::COOKING().get().id().obj()])) && EnchantedCrowns::should_activate(self, ItemId::CROWN_OF_THE_ARTISAN) {
            skill_xp *= 2;
            doubled_xp = true;
        }
        if use_fatigue {
            if self.f().fatigue.get() >= 150000 {
                ActionSender::send_message(self, &s("@gre@You are too tired to gain experience, get some rest!"));
                return;
            }
            let skill_i_ds: Array<i32> = arr!([Skill::ATTACK().get().id().unwrap(), Skill::DEFENSE().get().id().unwrap(), Skill::STRENGTH().get().id().unwrap(), Skill::HITS().get().id().unwrap()]);
            if !DataConversions::in_array(&skill_i_ds, skill) {
                self.f().fatigue.add(skill_xp * 8);
            } else {
                self.f().fatigue.add(skill_xp * 5);
            }
            if self.f().fatigue.get() > 150000 {
                self.f().fatigue.set(150000);
            }
        }
        if doubled_xp {
            self.player_server_message(MessageType::QUEST, &s("Your crown shines and you become more experienced"));
            EnchantedCrowns::use_charge(self, ItemId::CROWN_OF_THE_ARTISAN);
        }
        if self.get_location().on_tutorial_island() {
            if self.get_skills().get_experience(skill) + skill_xp > 200 {
                if skill == Skill::FISHING().get().id().unwrap() {
                    self.get_skills().set_experience(skill, 200);
                }
            }
        }
        let mut this_xp: i32 = skill_xp;
        let not_iron_man: bool = true;
        this_xp = i32::min(this_xp, skill_xp);
        this_xp = ((this_xp as f64) * (self.get_experience_multiplier(skill))) as i32;
        self.get_skills().add_experience(skill, this_xp);
        if use_fatigue {
            ActionSender::send_fatigue(self);
        }
    }
    pub fn inc_quest_points(&self, amount: i32) {
        self.set_quest_points(self.get_quest_points() + amount);
    }
    pub fn increment_sleep_tries(&self) {
        self.f().incorrect_sleep_tries.add(1);
    }
    pub fn increment_activity(&self, amount: i32) {
        if !(1289 < ItemId::CAT.id()) {
            self.f().activity.add(amount);
            if self.f().activity.get() >= 50 {
                self.f().activity.sub(50);
                self.get_world().get_server().get_plugin_handler().up::<IPluginHandler>().handle_plugin_3(CatGrowthTrigger::CLASS, self, &arr!([self.obj()]));
            }
        }
    }
    pub fn time_increment_activity(&self) {
        self.increment_activity(5);
    }
    pub fn step_increment_activity(&self) {
        self.increment_activity(2);
    }
    pub fn change_zone(&self) {
        if 1289 < ItemId::CHEESE.id() {
            self.get_world().get_server().get_plugin_handler().up::<IPluginHandler>().handle_plugin_3(WineFermentTrigger::CLASS, self, &arr!([self.obj()]));
        }
    }
    pub fn get_group_id(&self) -> i32 {
        return self.f().group_id.get();
    }
    pub fn set_group_id(&self, id: i32) {
        self.get_update_flags().set_appearance_changed(true);
        self.f().group_id.set(id);
    }
    pub fn is_owner(&self) -> bool {
        return self.f().group_id.get() == Group::OWNER;
    }
    pub fn set_owner(&self, owner: i32) {
        self.f().owner.set(owner);
    }
    pub fn is_admin(&self) -> bool {
        return self.f().group_id.get() == Group::ADMIN || self.is_owner();
    }
    pub fn is_super_mod(&self) -> bool {
        return self.f().group_id.get() == Group::SUPER_MOD || self.is_admin();
    }
    pub fn is_mod(&self) -> bool {
        return self.f().group_id.get() == Group::MOD || self.is_super_mod();
    }
    pub fn is_player_mod(&self) -> bool {
        return self.f().group_id.get() == Group::PLAYER_MOD || self.is_mod();
    }
    pub fn is_dev(&self) -> bool {
        return self.f().group_id.get() == Group::DEV || self.is_admin();
    }
    pub fn is_event(&self) -> bool {
        return self.f().group_id.get() == Group::EVENT || self.is_mod() || self.is_dev();
    }
    pub fn has_elevated_priveledges(&self) -> bool {
        match self.f().group_id.get() {
            Group::OWNER | Group::ADMIN | Group::SUPER_MOD | Group::MOD => {
                return true;
            }
            _ => {}
        }
        return false;
    }
    pub fn is_changing_appearance(&self) -> bool {
        return self.f().changing_appearance.get();
    }
    pub fn set_changing_appearance(&self, b: bool) {
        self.f().changing_appearance.set(b);
    }
    pub fn is_changing_recovery(&self) -> bool {
        return self.f().changing_recovery.get();
    }
    pub fn set_changing_recovery(&self, b: bool) {
        self.f().changing_recovery.set(b);
    }
    pub fn is_changing_details(&self) -> bool {
        return self.f().changing_details.get();
    }
    pub fn set_changing_details(&self, b: bool) {
        self.f().changing_details.set(b);
    }
    pub fn is_antidote_protected(&self) -> bool {
        return System::current_time_millis() - self.f().last_antidote.get() < (self.f().poison_protection_time.get() as i64);
    }
    pub fn is_logged_in(&self) -> bool {
        return self.f().logged_in.get();
    }
    pub fn set_logged_in(&self, logged_in: bool) {
        if logged_in {
            self.f().current_login.set(System::current_time_millis());
            if self.get_cache().has_key(&s("poisoned")) {
                self.start_poison_event();
                let poison_event: PoisonEvent = self.get_attribute_2(&s("poisonEvent"), &null::<PoisonEvent>());
                poison_event.set_poison_power(self.get_cache().get_int(&s("poisoned")));
            }
            self.f().prayer_state_points.set(self.get_skills().get_level(Skill::PRAYER().get().id().unwrap()) * 120);
            self.f().prayer_drain_event.set(PrayerDrainEvent::new(&self.get_world(), self));
            self.get_world().get_server().get_game_event_handler().add(&self.f().prayer_drain_event.get());
            self.get_world().get_server().get_game_event_handler().add(&self.get_stat_restoration_event());
        }
        self.f().logged_in.set(logged_in);
    }
    pub fn get_deny_all_logout_requests(&self) -> bool {
        return self.f().deny_all_logout_requests.get();
    }
    pub fn is_male(&self) -> bool {
        return self.f().male_gender.get();
    }
    pub fn set_male(&self, male: bool) {
        self.f().male_gender.set(male);
    }
    pub fn is_muted(&self) -> bool {
        let mute_expires: i64 = self.get_mute_expires();
        if mute_expires == 0 {
            return false;
        }
        if mute_expires == -1 {
            return true;
        }
        return mute_expires - System::current_time_millis() > 0;
    }
    pub fn is_global_muted(&self) -> bool {
        if self.get_cache().has_key(&s("global_mute")) {
            let global_mute: i64 = self.get_cache().get_long(&s("global_mute"));
            return global_mute - System::current_time_millis() > 0 || global_mute == -1;
        }
        return false;
    }
    pub fn is_ranging(&self) -> bool {
        return !self.f().range_event.get().is_null() || !self.f().throwing_event.get().is_null();
    }
    pub fn set_requires_offer_update(&self, b: bool) {
        self.f().requires_offer_update.set(b);
    }
    pub fn is_skulled(&self) -> bool {
        return !self.f().skull_event.get().is_null();
    }
    pub fn is_charged(&self) -> bool {
        return !self.f().charge_event.get().is_null();
    }
    pub fn get_skull_type(&self) -> i32 {
        if self.is_skulled() {
            return 1;
        }
        return 0;
    }
    pub fn is_sleeping(&self) -> bool {
        return self.f().sleeping.get();
    }
    pub fn set_sleeping(&self, is_sleeping: bool) {
        self.f().sleeping.set(is_sleeping);
    }
    pub fn set_suspicious_player(&self, suspicious: bool, reason: &Str) {
        self.f().suspicious_player.set(suspicious);
    }
    pub fn killed_by(&self, mob: &Mob) {
        if !self.is_logged_in() {
            return;
        }
        if Mob::f(self).killed.get() {
            return;
        }
        Mob::f(self).killed.set(true);
        ActionSender::send_sound(self, &s("death"));
        ActionSender::send_died(self);
        if self.get_location().on_tutorial_island() && (mob.is_npc() && mob.get_id() == NpcId::PETER_SKIPPIN.id()) {
            Mob::f(self).killed.set(false);
            self.reset_combat_event();
            self.set_last_opponent(&null());
            self.get_skills().set_level(Skill::HITS().get().id().unwrap(), self.get_skills().get_max_stat(Skill::HITS().get().id().unwrap()));
            self.set_busy(false);
            self.skip_tutorial();
            return;
        }
        let projectile_event: ProjectileEvent = self.get_attribute::<ProjectileEvent>(&s("projectile"));
        if !projectile_event.is_null() {
            projectile_event.set_canceled(true);
        }
        self.get_settings().get_attacked_by().clear();
        self.get_cache().store_string_long(&s("last_death"), System::current_time_millis());
        let player: Player = if mob.is::<Player>() { mob.cast::<Player>() } else { null() };
        if !player.is_null() {
            player.message(&Str::format(&s("You have defeated %s!"), &arr!([self.get_username().obj()])));
            ActionSender::send_sound(&player, &s("victory"));
            if player.get_location().in_wilderness() {
                let mut kill_type_id: i32 = 0;
                match player.get_kill_type().checked() {
                    KillType::COMBAT => {
                        let weapon_id: i32 = player.get_equipped_weapon_id();
                        if weapon_id == ItemId::NOTHING.id() || weapon_id == ItemId::PHOENIX_CROSSBOW.id() || weapon_id == ItemId::CROSSBOW.id() {
                            kill_type_id = 16;
                        } else {
                            kill_type_id = weapon_id;
                        }
                    }
                    KillType::RANGED => {
                        kill_type_id = -2;
                    }
                    _ => {
                        kill_type_id = -1;
                    }
                }
                self.get_world().send_killed_update(self.get_username_hash(), player.get_username_hash(), kill_type_id);
                player.inc_kills();
                self.inc_deaths();
            }
            let total_blocked_damage: i32 = player.get_tracked_blocked_damage(self);
            if total_blocked_damage > 0 {
                player.player_server_message(MessageType::QUEST, &cat!("@dcy@Your defense cape blocked ", total_blocked_damage, " damage!"));
            }
            for cur_player in self.get_world().get_players().each() {
                if cur_player.get_tracked_damage(self) != -1 {
                    cur_player.reset_tracked_damage_and_blocked_damage(self);
                }
            }
        }
        self.get_world().register_item(&GroundItem::new_6(&self.get_world(), ItemId::BONES.id(), self.get_x(), self.get_y(), 1, &player));
        if self.get_duel().is_duel_active() || !player.is_null() && player.get_duel().is_duel_active() {
            self.get_duel().drop_on_death();
        } else if !self.has_elevated_priveledges() {
            self.get_carried_items().get_inventory().drop_on_death(mob);
        }
        self.reset_combat_event();
        self.set_last_opponent(&null());
        if self.get_cache().has_key(&s("death_location_x")) || self.get_cache().has_key(&s("death_location_y")) {
            self.set_location_2(&Point::location(self.get_cache().get_int(&s("death_location_x")), self.get_cache().get_int(&s("death_location_y"))), true);
        } else {
            self.set_location_2(&Point::location(120, 648), true);
        }
        ActionSender::send_world_info(self);
        ActionSender::send_equipment_stats(self);
        ActionSender::send_inventory(self);
        self.reset_path();
        let party: bool = false;
        if party {
            self.get_party().send_party();
        }
        self.cure();
        self.get_skills().normalize();
        if party {
            self.get_party().send_party();
        }
        self.get_update_flags().reset();
        self.remove_skull();
        self.get_world().get_server().get_game_event_handler().add(&PlayerDelayedEvent3::new(self, &self.get_world(), self, 640 * 5_i64, &s("Reset Killed")));
    }
    pub fn get_equipped_weapon_id(&self) -> i32 {
        {
            for i in self.get_carried_items().get_inventory().get_items().each() {
                if i.is_wielded() && i.get_def(&self.get_world()).get_wield_position() == 4 {
                    return i.get_catalog_id();
                }
            }
        }
        return -1;
    }
    pub fn logged_in(&self) -> bool {
        return self.f().logged_in.get();
    }
    pub fn message(&self, string: &Str) {
        ActionSender::send_message(self, string);
    }
    pub fn player_server_message(&self, type_: MessageType, string: &Str) {
        ActionSender::send_player_server_message(self, type_, string);
    }
    pub fn teleport(&self, x: i32, y: i32) {
        self.teleport_3(x, y, false);
    }
    pub fn add_private_message(&self, private_message: &PrivateMessage) {
        if self.get_private_message_queue().size() < 2 {
            self.get_private_message_queue().add(private_message);
        }
    }
    pub fn update_client_activity(&self) {
        self.f().last_client_activity.set(System::current_time_millis());
    }
    pub fn play_sound(&self, sound: &Str) {
        ActionSender::send_sound(self, sound);
    }
    pub fn add_to_packet_queue(&self, packet: &Packet) {
        self.update_client_activity();
        let packet_id: i32 = packet.get_id();
        if self.f().incoming_packets.get().size() <= 100 {
            {
                self.f().incoming_packets.get().add(packet);
                self.f().active_packets.get().add(&Some(packet_id));
            }
        }
    }
    pub fn process_tick(&self) {
        self.get_world().get_server().increment_last_incoming_packets_duration(self.process_incoming_packets());
        self.get_world().get_server().increment_last_execute_walk_to_actions_duration(self.get_world().get_server().get_game_updater().execute_walk_to_actions(self));
        self.get_world().get_server().increment_last_events_duration(self.get_world().get_server().get_game_event_handler().run_player_events(self));
        self.get_world().get_server().increment_last_process_players_duration(self.get_world().get_server().get_game_updater().move_player(self));
        self.get_world().get_server().increment_last_process_message_queues_duration(self.get_world().get_server().get_game_updater().process_message_queue(self));
    }
    pub fn update_position(&self) {
        let npc: Npc = self.get_interacting_npc();
        let interaction: NpcInteraction = self.get_npc_interaction();
        Mob::mob_update_position(self);
        if !npc.is_null() {
            match interaction.checked() {
                NpcInteraction::NPC_TALK_TO | NpcInteraction::NPC_GNOMEBALL_OP | NpcInteraction::NPC_USE_ITEM => {
                    if !self.in_combat() && self.finished_path() {
                        self.face(&npc);
                    }
                }
                _ => {
                }
            }
        }
        if self.is_following() && self.get_end_follow_radius() > -1 && self.get_follow_event().get_times_ran() >= 1 && self.within_range_entity_int(&self.get_following(), self.get_end_follow_radius()) && PathValidation::check_adjacent_distance_5(&self.get_world(), &self.get_location(), &self.get_following().get_location(), true, false) {
            self.reset_following();
            self.reset_path();
        }
    }
    pub fn process_logout(&self) {
        if self.has_unregister_request() {
            self.get_unregister_request().execute_unregister_request();
            self.unset_unregister_request();
        }
        if self.is_unregistering() && self.is_logged_in() {
            self.get_world().unregister_player(self);
        }
    }
    pub fn send_updates(&self) {
        self.get_world().get_server().increment_last_update_clients_duration(self.get_world().get_server().get_game_updater().update_client(self));
        self.get_world().get_server().increment_last_outgoing_packets_duration(self.process_outgoing_packets());
    }
    pub fn process_incoming_packets(&self) -> i64 {
        return self.get_world().get_server().bench(&Runnable::new({ let this = self.clone(); move || {
            if this.f().channel.get().is_null() || !this.f().channel.get().is_open() && !this.f().channel.get().is_writable() {
                return;
            }
            {
                let mut packet: Packet = this.f().incoming_packets.get().poll();
                while !packet.is_null() {
                    let cur_packet: Packet = packet.clone();
                    let packet_time: i64 = this.get_world().get_server().bench(&Runnable::new({ let cur_packet = cur_packet.clone(); let this = this.clone(); move || {
                        this.f().active_packets.get().remove_at(this.f().active_packets.get().index_of(&Some(cur_packet.get_id())));
                        let mut parser: PayloadParser = null();
                        parser = Payload203Parser::new().up();
                        let res: AbstractStruct = parser.parse(&cur_packet, &this);
                        if !res.is_null() {
                            let mut could_process: bool = false;
                            let result201: Result<Flow<()>, Throwable> = attempt(|| {
                                could_process = PayloadProcessorManager::processed(&res, &this);
                                Flow::Next
                            });
                            match result201 {
                                Ok(Flow::Next) => {}
                                Ok(_) => unreachable!(),
                                Err(thrown) => {
                                    {
                                        let e = thrown;
                                        could_process = false;
                                    }
                                }
                            }
                            if !could_process {
                                this.unregister(UnregisterForcefulness::WAIT_UNTIL_COMBAT_ENDS, &s("Malformed packet!"));
                            }
                        }
                    } }));
                    this.get_world().get_server().add_incoming_packet_duration(cur_packet.get_id(), packet_time);
                    this.get_world().get_server().increment_incoming_packet_count(cur_packet.get_id());
                    packet = this.f().incoming_packets.get().poll();
                }
                this.f().incoming_packets.get().clear();
            }
        } }));
    }
    pub fn process_outgoing_packets(&self) -> i64 {
        return self.get_world().get_server().bench(&Runnable::new({ let this = self.clone(); move || {
            if this.f().channel.get().is_null() || !this.f().channel.get().is_open() || !this.is_logged_in() || !this.f().channel.get().is_active() || !this.f().channel.get().is_writable() {
                return;
            }
            {
                let result101: Result<Flow<()>, Throwable> = attempt(|| {
                    for outgoing in this.f().outgoing_packets.get().each() {
                        let packet_time: i64 = this.get_world().get_server().bench(&Runnable::new({ let outgoing = outgoing.clone(); let this = this.clone(); move || {
                            this.f().channel.get().write_and_flush(&outgoing.obj());
                        } }));
                        this.get_world().get_server().add_outgoing_packet_duration(outgoing.get_id(), packet_time);
                        this.get_world().get_server().increment_outgoing_packet_count(outgoing.get_id());
                    }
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
                this.f().outgoing_packets.get().clear();
            }
        } }));
    }
    pub fn remove_skull(&self) {
        if !self.f().skull_event.get().is_null() {
            self.f().skull_event.get().stop();
            self.f().skull_event.set(null());
        }
        self.f().cache.get().remove(&s("skull_remaining"));
        self.get_update_flags().set_appearance_changed(true);
    }
    pub fn requires_offer_update(&self) -> bool {
        return self.f().requires_offer_update.get();
    }
    pub fn reset_all(&self) {
        self.reset_all_2(true, true);
    }
    pub fn reset_all_2(&self, reset_walk_action: bool, reset_following: bool) {
        self.interrupt_plugins();
        let npc: Npc = self.get_interacting_npc();
        if !npc.is_null() && !npc.get_interacting_player().is_null() && npc.get_interacting_player().obj().equals(&self.obj()) {
            npc.set_npc_interaction(null());
            npc.set_interacting_player(&null());
        }
        self.set_npc_interaction(null());
        self.set_interacting_npc(&null());
        self.reset_all_except_trade_or_duel_3(true, reset_walk_action, reset_following);
        self.get_trade().reset_all();
        self.get_duel().reset_all();
        Mob::f(self).drop_item_event.set(null());
        self.set_attribute(&s("auctionhouse"), &Object::from(false));
    }
    pub fn reset_all_except_dueling(&self) {
        self.reset_all_except_trade_or_duel(true);
        self.get_trade().reset_all();
    }
    pub fn reset_all_except_trade_or_duel(&self, reset_bank: bool) {
        self.reset_all_except_trade_or_duel_3(reset_bank, true, true);
    }
    pub fn reset_all_except_trade_or_duel_3(&self, reset_bank: bool, reset_walk_action: bool, reset_following: bool) {
        self.reset_cannon_event();
        self.set_attribute(&s("bank_pin_entered"), &s("cancel").obj());
        if reset_walk_action && !self.get_walk_to_action().is_null() {
            self.set_walk_to_action(&null());
        }
        if !self.get_menu().is_null() {
            self.f().menu.set(null());
        }
        if !self.get_menu_handler().is_null() {
            self.reset_menu_handler();
        }
        if self.accessing_bank() && reset_bank {
            self.reset_bank();
        }
        if self.accessing_shop() {
            self.reset_shop();
        }
        if reset_following && self.is_following() {
            self.reset_following();
        }
        if reset_following && !self.get_possessing().is_null() {
            self.reset_following();
        }
        if self.is_ranging() {
            self.reset_range();
        }
    }
    pub fn reset_all_except_trading(&self) {
        self.reset_all_except_trade_or_duel(true);
        self.get_duel().reset_all();
    }
    pub fn reset_bank(&self) {
        self.set_accessing_bank(false);
        ActionSender::hide_bank(self);
    }
    pub fn reset_menu_handler(&self) {
        self.reset_menu_handler_1(true);
    }
    pub fn reset_menu_handler_1(&self, hide_menu: bool) {
        self.set_option(-1);
        self.f().menu.set(null());
        self.f().menu_handler.set(null());
        if hide_menu {
            ActionSender::hide_menu(self);
        }
    }
    pub fn cancel_menu_handler(&self) {
        if !self.f().menu_handler.get().is_null() {
            self.f().canceled_menu_handler.set(true);
            self.reset_menu_handler_1(false);
            self.set_busy(false);
        }
    }
    pub fn reset_range(&self) {
        if !self.f().range_event.get().is_null() {
            self.f().range_event.get().stop();
            self.f().range_event.set(null());
        }
        if !self.f().throwing_event.get().is_null() {
            self.f().throwing_event.get().stop();
            self.f().throwing_event.set(null());
        }
    }
    pub fn reset_shop(&self) {
        if !self.f().shop.get().is_null() {
            self.f().shop.get().remove_player(self);
            self.f().shop.set(null());
            ActionSender::hide_shop(self);
        }
    }
    pub fn reset_sleep_tries(&self) {
        self.f().incorrect_sleep_tries.set(0);
    }
    pub fn save(&self) {
        self.save_2(false, false);
    }
    pub fn save_2(&self, logout: bool, force: bool) {
        if (!logout || self.is_logging_out()) && self.is_saving() && !force {
            return;
        }
        self.set_saving(true);
        if logout {
            self.set_logging_out(true);
        }
        self.get_world().get_server().get_login_executor().add(&PlayerSaveRequest::new(&self.get_world().get_server(), self, logout));
    }
    pub fn logout(&self) {
        let result1: Result<Flow<()>, Throwable> = attempt(|| {
            ActionSender::send_logout_request_confirm(self);
            Flow::Next
        });
        match result1 {
            Ok(Flow::Next) => {}
            Ok(_) => unreachable!(),
            Err(thrown) => {
                if thrown.is_a("NullPointerException") {
                    let ex = thrown;
                } else { throw(thrown) }
            }
        }
        let trawler_instance: FishingTrawler = self.get_world().get_fishing_trawler(self);
        self.reset_all();
        let opponent: Mob = self.get_opponent();
        if !opponent.is_null() {
            self.reset_combat_event();
        }
        let last_opponent: Mob = self.get_last_opponent();
        if !last_opponent.is_null() && self.obj().equals(&last_opponent.get_last_opponent().obj()) {
            last_opponent.set_last_opponent(&null());
        }
        self.set_last_opponent(&null());
        if !trawler_instance.is_null() && trawler_instance.get_players().contains(self) {
            trawler_instance.disconnect_player(self, true);
        }
        if self.get_location().in_mage_arena_log_out_zone() {
            self.teleport(228, 109);
        }
        if self.get_location().in_ibans_chamber_log_out_zone() {
            self.teleport(791, 3469);
        }
        self.get_cache().set(&s("kitten_events"), self.get_attribute_2(&s("kitten_events"), &Some(0)).unwrap());
        self.get_cache().set(&s("kitten_hunger"), self.get_attribute_2(&s("kitten_hunger"), &Some(0)).unwrap());
        self.get_cache().set(&s("kitten_loneliness"), self.get_attribute_2(&s("kitten_loneliness"), &Some(0)).unwrap());
        self.get_cache().set(&s("gnomeball_goals"), self.get_attribute_2(&s("gnomeball_goals"), &Some(0)).unwrap());
        self.get_cache().set(&s("gnomeball_npc"), self.get_attribute_2(&s("gnomeball_npc"), &Some(0)).unwrap());
        self.save_2(true, false);
    }
    pub fn send_member_error_message(&self) {
        self.message(&self.f().member_message.get());
    }
    pub fn send_quest_complete<'a>(&'a self, quest_id: i32) -> Later<'a, ()> {
        Box::pin(async move {
            if self.get_quest_stage(quest_id) != -1 {
                self.get_world().get_quest(quest_id).handle_reward(self).await;
                self.update_quest_stage(quest_id, -1);
                ActionSender::send_stats(self);
            }
        })
    }
    pub fn send_mini_game_complete(&self, mini_game_id: i32, message: &Optional<Str>) {
        self.get_world().get_mini_game(mini_game_id).handle_reward(self);
    }
    pub fn set_accessing_bank(&self, b: bool) {
        self.f().in_bank.set(b);
    }
    pub fn set_accessing_shop(&self, shop: &Shop) {
        self.f().shop.set(shop.clone());
        if !shop.is_null() {
            shop.add_player(self);
        }
    }
    pub fn set_cast_timer_1(&self, timer: i64) {
        self.f().last_spell_cast.set(timer);
    }
    pub fn set_cast_timer(&self) {
        self.f().last_spell_cast.set(System::current_time_millis());
    }
    pub fn set_skull_timer(&self, timer: i64) {
        self.f().last_skull_event.set(timer);
    }
    pub fn set_charge_timer(&self, timer: i64) {
        self.f().last_charge_event.set(timer);
    }
    pub fn set_cure_poison_protection(&self) {
        let remaining_protection: i64 = self.f().last_antidote.get() + (self.f().poison_protection_time.get() as i64) - System::current_time_millis();
        if remaining_protection > 180000 {
            return;
        }
        self.f().last_antidote.set(System::current_time_millis());
        self.f().poison_protection_time.set(180000);
    }
    pub fn set_antidote_protection(&self) {
        self.f().last_antidote.set(System::current_time_millis());
        self.f().poison_protection_time.set(360000);
    }
    pub fn set_last_report(&self) {
        self.f().last_report.set(System::current_time_millis());
    }
    pub fn set_quest_stage(&self, q: i32, stage: i32) {
        self.get_quest_stages().put(&Some(q), &Some(stage));
    }
    pub fn update_quest_stage(&self, q: i32, stage: i32) {
        self.get_quest_stages().put(&Some(q), &Some(stage));
        ActionSender::send_quest_info_3(self, q, stage);
    }
    pub fn update_quest_stage_questinterface_int(&self, q: &QuestInterface, stage: i32) {
        self.get_quest_stages().put(&Some(q.get_quest_id()), &Some(stage));
        ActionSender::send_quest_info_3(self, q.get_quest_id(), stage);
    }
    pub fn set_skulled_on(&self, player: &Player) {
        player.get_settings().add_attacked_by(self);
        if System::current_time_millis() - self.get_settings().last_attacked_by(player) > 1200000 {
            self.add_skull(1200000);
            self.f().cache.get().store_string_long(&s("skull_remaining"), 1200000);
            self.f().cache.get().store_string_long(&s("last_skull"), System::current_time_millis() - self.get_settings().last_attacked_by(player));
        }
        player.get_update_flags().set_appearance_changed(true);
    }
    pub fn set_spell_fail(&self) {
        self.f().last_spell_cast.set(System::current_time_millis() + 20000);
    }
    pub fn start_sleep_event(&self, bed: bool) {
        let sleep_event: DelayedEvent = PlayerDelayedEvent4::new(self, bed, &self.get_world(), self, 640, &s("Start Sleep Event"), DuplicationStrategy::ONE_PER_MOB).up();
        self.f().sleep_state_fatigue.set(self.f().fatigue.get());
        ActionSender::send_sleep_fatigue(self, self.f().sleep_state_fatigue.get());
        self.get_world().get_server().get_game_event_handler().add_or_update(&sleep_event);
    }
    pub fn teleport_3(&self, x: i32, y: i32, bubble: bool) {
        if self.in_combat() {
            self.set_last_opponent(&null());
            Mob::f(self).combat_event.get().reset_combat();
        }
        if bubble {
            for player in self.get_view_area().get_players_in_view().each() {
                if !self.is_invisible_to(&player) {
                    ActionSender::send_tele_bubble(&player, self.get_x(), self.get_y(), false);
                }
            }
            ActionSender::send_tele_bubble(self, self.get_x(), self.get_y(), false);
        }
        self.set_location_2(&Point::location(x, y), true);
        self.reset_path();
        ActionSender::send_world_info(self);
    }
    pub fn set_location_2(&self, point: &Point, teleported: bool) {
        if teleported || self.get_skull_type() == 2 || self.get_skull_type() == 0 {
            self.get_update_flags().set_appearance_changed(true);
            if teleported {
                self.set_teleporting(true);
            }
        }
        if self.f().scenery_morph.get() >= 0 {
            self.do_scenery_morph_walk(point);
        }
        Mob::mob_set_location_2(self, point, teleported);
    }
    pub fn do_scenery_morph_walk(&self, point: &Point) {
        let morph_object: GameObject = self.get_view_area().get_game_object(&self.get_location());
        if !morph_object.is_null() {
            self.reset_scenery(&morph_object);
        }
        let new_object: GameObject = GameObject::new_5(&self.get_world(), point, self.f().scenery_morph.get(), 0, 0);
        self.get_world().register_game_object(&new_object);
    }
    pub fn produce_under_attack(&self) {
        self.get_world().produce_under_attack_player(self);
    }
    pub fn check_under_attack(&self) -> bool {
        return self.get_world().check_under_attack(self);
    }
    pub fn release_under_attack(&self) {
        self.get_world().release_under_attack_player(self);
    }
    pub fn to_string(&self) -> Str {
        return cat!("[Player:", self.get_index(), ":", self.f().username.get(), " @ (", self.get_x(), ", ", self.get_y(), ")]");
    }
    pub fn update_worn_items(&self, index_position: i32, appearance_id: i32) {
        self.update_worn_items_4(index_position, appearance_id, 0, false);
    }
    pub fn update_worn_items_4(&self, index_position: i32, appearance_id: i32, wearable_id: i32, is_equipped: bool) {
        if index_position <= 11 {
            if self.ring_morph_allows() {
                self.f().worn_items.get().set(index_position, appearance_id);
                self.get_update_flags().set_appearance_changed(true);
            }
        } else {
            if index_position == AppearanceId::SLOT_MORPHING_RING {
                let new_appearance: AppearanceId = AppearanceId::get_by_id(Some(appearance_id));
                if new_appearance != AppearanceId::NOTHING {
                    if appearance_id != AppearanceId::NOTHING.id() {
                        self.enter_morph(appearance_id);
                    }
                } else {
                    self.exit_morph();
                }
            }
        }
    }
    pub fn ring_morph_allows(&self) -> bool {
        if self.get_carried_items().get_equipment().is_null() {
            return true;
        } else {
            let worn_ring: Item = self.get_carried_items().get_equipment().get_ring_item();
            if worn_ring.is_null() || worn_ring.get_def(&self.get_world()).get_appearance_id() == AppearanceId::NOTHING.id() {
                return true;
            }
        }
        return false;
    }
    pub fn get_private_message_queue(&self) -> List<PrivateMessage> {
        return self.f().private_message_queue.get();
    }
    pub fn get_quest_stages(&self) -> Map<Option<i32>, Option<i32>> {
        return self.f().quest_stages.get();
    }
    pub fn get_kills(&self) -> i32 {
        return self.f().kills.get();
    }
    pub fn set_kills(&self, i: i32) {
        self.f().kills.set(i);
    }
    pub fn get_open_pk_points(&self) -> i64 {
        return self.f().open_pk_points.get();
    }
    pub fn set_open_pk_points(&self, open_pk_points: i64) {
        self.f().open_pk_points.set(open_pk_points);
        ActionSender::send_points(self);
    }
    pub fn get_deaths(&self) -> i32 {
        return self.f().deaths.get();
    }
    pub fn get_npc_kills(&self) -> i32 {
        return self.f().npc_kills.get();
    }
    pub fn get_recent_npc_kills(&self) -> i32 {
        if self.get_last_npc_killed_id() == -1 {
            return 0;
        }
        return self.get_kill_cache().get_or_default(&Some(self.get_last_npc_killed_id()), &Some(0)).unwrap();
    }
    pub fn set_deaths(&self, i: i32) {
        self.f().deaths.set(i);
    }
    pub fn set_npc_kills(&self, i: i32) {
        self.f().npc_kills.set(i);
        ActionSender::send_npc_kills(self);
    }
    pub fn get_last_executed_walk_to_action(&self) -> WalkToAction {
        return self.f().last_executed_walk_to_action.get();
    }
    pub fn set_last_executed_walk_to_action(&self, last_executed_walk_to_action: &WalkToAction) {
        self.f().last_executed_walk_to_action.set(last_executed_walk_to_action.clone());
    }
    pub fn inc_deaths(&self) {
        self.f().deaths.add(1);
    }
    pub fn inc_kills(&self) {
        self.f().kills.add(1);
    }
    pub fn inc_npc_kills(&self) {
        self.f().npc_kills.add(1);
    }
    pub fn get_walk_to_action(&self) -> WalkToAction {
        return self.f().walk_to_action.get();
    }
    pub fn set_walk_to_action(&self, action: &WalkToAction) {
        self.f().walk_to_action.set(action.clone());
    }
    pub fn get_elixir(&self) -> i32 {
        if self.get_cache().has_key(&s("elixir_time")) {
            let now: i32 = (System::current_time_millis() / 1000) as i32;
            let time: i32 = (self.get_cache().get_long(&s("elixir_time")) as i32) - now;
            return i32::max(time, 0);
        }
        return 0;
    }
    pub fn get_block_global_friend(&self) -> Option<bool> {
        if self.get_location().on_tutorial_island() && !self.is_mod() {
            return Some(true);
        }
        if self.get_total_level() < 0 && !self.is_player_mod() {
            return Some(true);
        }
        if self.get_cache().has_key(&s("setting_block_global_friend")) {
            return self.get_cache().get_boolean(&s("setting_block_global_friend"));
        }
        return Some(false);
    }
    pub fn get_settings(&self) -> PlayerSettings {
        return self.f().player_settings.get();
    }
    pub fn get_social(&self) -> Social {
        return self.f().social.get();
    }
    pub fn get_prayers(&self) -> Prayers {
        return self.f().prayers.get();
    }
    pub fn get_icon(&self) -> i32 {
        if self.f().preferred_icon.get() != -1 {
            if self.is_admin() {
                return self.f().preferred_icon.get();
            }
        }
        if self.is_admin() {
            return 50331647;
        }
        if self.is_mod() {
            return 67108863;
        }
        if self.is_player_mod() {
            return 67108863;
        }
        return 0;
    }
    pub fn get_icon_authentic(&self) -> i8 {
        if self.f().preferred_icon.get() != -1 {
            if self.is_admin() || self.is_mod() || self.is_dev() || self.is_event() {
                return (self.f().preferred_icon.get() & 255) as i8;
            }
            if self.is_player_mod() {
                if (((self.f().preferred_icon.get() & 255) as i8) as i32) != 2 {
                    return (self.f().preferred_icon.get() & 255) as i8;
                }
            }
        }
        if self.is_admin() {
            return 2;
        }
        if self.is_mod() {
            return 2;
        }
        if self.is_dev() {
            return 2;
        }
        if self.is_event() {
            return 2;
        }
        if self.is_player_mod() {
            return 1;
        }
        return 0;
    }
    pub fn get_trade(&self) -> Trade {
        return self.f().trade.get();
    }
    pub fn get_duel(&self) -> Duel {
        return self.f().duel.get();
    }
    pub fn get_database_id(&self) -> i32 {
        return Entity::get_id(self);
    }
    pub fn set_database_id(&self, i: i32) {
        Entity::set_id(self, i);
    }
    pub fn get_party(&self) -> Party {
        return self.f().party.get();
    }
    pub fn seconds_untill_pool(&self) -> i64 {
        return 90 - (System::current_time_millis() - (if self.get_cache().has_key(&s("last_death")) { self.get_cache().get_long(&s("last_death")) } else { 0 })) / 1000;
    }
    pub fn can_use_pool(&self) -> bool {
        return System::current_time_millis() - (if self.get_cache().has_key(&s("last_death")) { self.get_cache().get_long(&s("last_death")) } else { 0 }) > 90000;
    }
    pub fn add_npc_kill(&self, n: &Npc, send_update: bool) {
        let kills: i32 = if self.get_kill_cache().contains_key(&Some(n.get_id())) { self.get_kill_cache().get(&Some(n.get_id())).unwrap() + 1 } else { 1 };
        self.get_kill_cache().put(&Some(n.get_id()), &Some(kills));
        self.set_kill_cache_updated(true);
        if send_update {
            self.message(&cat!("Your ", n.get_def().get_name(), " kill count is: @red@", kills, "@whi@."));
        }
    }
    pub fn has_higher_rank_than(&self, observer: &Entity) -> bool {
        if !observer.is::<Player>() {
            return true;
        }
        let subject: Player = self.clone();
        let obs: Player = observer.cast::<Player>();
        return subject.get_group_id() < obs.get_group_id();
    }
    pub fn is_invisible_to(&self, observer: &Entity) -> bool {
        return self.state_is_invisible() && self.has_higher_rank_than(observer);
    }
    pub fn cache_is_invisible(&self) -> bool {
        if !self.get_cache().has_key(&s("invisible")) {
            return false;
        }
        return self.get_cache().get_boolean(&s("invisible")).unwrap();
    }
    pub fn state_is_invisible(&self) -> bool {
        return self.cache_is_invisible();
    }
    pub fn set_cache_invisible(&self, invisible: bool) -> bool {
        self.get_update_flags().set_appearance_changed(true);
        self.get_cache().store(&s("invisible"), Some(invisible));
        return invisible;
    }
    pub fn is_invulnerable_to(&self, observer: &Entity) -> bool {
        return self.state_is_invulnerable() && self.has_higher_rank_than(observer);
    }
    pub fn cache_is_invulnerable(&self) -> bool {
        if !self.get_cache().has_key(&s("invulnerable")) {
            return false;
        }
        return self.get_cache().get_boolean(&s("invulnerable")).unwrap();
    }
    pub fn state_is_invulnerable(&self) -> bool {
        return self.cache_is_invulnerable();
    }
    pub fn is_experience_frozen(&self) -> bool {
        if !self.get_cache().has_key(&s("freezexp")) {
            return false;
        }
        return self.get_cache().get_boolean(&s("freezexp")).unwrap();
    }
    pub fn ground_item_take(&self, item: &GroundItem) -> bool {
        let item_final: Item = Item::new_3(item.get_id(), item.get_amount(), item.get_noted());
        if item.get_owner_username_hash() == 0 || item.get_attribute_2(&s("npcdrop"), &Some(false)).unwrap() {
            item_final.set_attribute(&s("npcdrop"), &Object::from(true));
        }
        if !self.get_carried_items().get_inventory().can_hold(&item_final) {
            return false;
        }
        if item.is_removed() {
            return false;
        }
        self.get_world().unregister_item(item);
        self.play_sound(&s("takeobject"));
        self.get_carried_items().get_inventory().add(&item_final);
        return true;
    }
    pub fn check_ring_of_life(&self, hitter: &Mob) -> bool {
        if self.is_player() && self.get_carried_items().get_equipment().has_equipped(ItemId::RING_OF_LIFE.id()) && (!self.get_location().in_wilderness() || self.get_location().in_wilderness() && self.get_location().wilderness_level() <= Constants::GLORY_TELEPORT_LIMIT) {
            if (self.get_skills().get_level(Skill::HITS().get().id().unwrap()) as f32) / (self.get_skills().get_max_stat(Skill::HITS().get().id().unwrap()) as f32) <= 0.1_f32 {
                self.reset_combat_event();
                self.reset_range();
                self.reset_all();
                hitter.reset_combat_event();
                hitter.reset_range();
                if hitter.is_player() {
                    hitter.cast::<Player>().reset_all();
                }
                self.teleport_3(120, 648, false);
                self.message(&s("Your ring of Life shines brightly"));
                self.get_carried_items().shatter(&Item::new(ItemId::RING_OF_LIFE.id()));
                return true;
            }
        }
        return false;
    }
    pub fn get_carried_items(&self) -> CarriedItems {
        return self.f().carried_items.get().get();
    }
    pub fn get_projectile_radius(&self) -> i32 {
        let weapon_id: i32 = self.get_range_equip();
        let short_radius: bool = RangeUtils::is_crossbow(weapon_id) || RangeUtils::is_short_bow(weapon_id);
        return if short_radius { Mob::DEFAULT_PROJECTILE_RADIUS - 1 } else { Mob::DEFAULT_PROJECTILE_RADIUS };
    }
    pub fn want_unholy_symbols(&self) -> bool {
        if self.get_quest_stage(ServerConstantsQuests::OBSERVATORY_QUEST) > -1 {
            return true;
        }
        return false;
    }
    pub fn get_total_level(&self) -> i32 {
        return self.get_skills().get_total_level();
    }
    pub fn get_last_exchange_time(&self) -> i64 {
        return self.f().last_exchange_time.get();
    }
    pub fn set_last_exchange_time(&self) {
        self.f().last_exchange_time.set(System::current_time_millis());
    }
    pub fn set_client_version(&self, cv: i32) {
        self.f().client_version.set(cv);
    }
    pub fn supports_player_unlocked_appearances_packet(&self) -> bool {
        return self.f().client_version.get() >= 10009 && self.f().client_version.get() < 20000;
    }
    pub fn get_cert_opt_out(&self) -> bool {
        return self.get_cache().has_key(&s("cert_optout"));
    }
    pub fn get_uuid(&self) -> Uuid {
        return self.f().uuid.get();
    }
    pub fn enter_morph(&self, appearance_id: i32) {
        for i in 0..12 {
            self.f().worn_items.get().set(i, AppearanceId::NOTHING.id());
        }
        self.f().worn_items.get().set(AppearanceId::SLOT_BODY, appearance_id);
        self.get_update_flags().set_appearance_changed(true);
    }
    pub fn exit_morph(&self) {
        self.get_settings().get_appearance().restore_player_appearance();
        for i in 0..12 {
            self.update_worn_items(i, self.get_settings().get_appearance().get_sprite(i));
        }
        for item in self.get_carried_items().get_inventory().get_items().each() {
            if item.is_null() {
                continue;
            }
            let item_def: ItemDefinition = item.get_def(&self.get_world());
            if item.get_item_status().is_wielded() {
                self.update_worn_items_4(item_def.get_wield_position(), item_def.get_appearance_id(), item_def.get_wearable_id(), true);
            }
        }
        self.get_update_flags().set_appearance_changed(true);
    }
    pub fn set_client_limitations(&self, cl: &ClientLimitations) {
        self.f().client_limitations.set(cl.clone());
    }
    pub fn get_client_limitations(&self) -> ClientLimitations {
        return self.f().client_limitations.get();
    }
    pub fn is_known_player(&self, pid: i32) -> bool {
        {
            let mut i: i32 = 0;
            while i < self.f().known_players_count.get() {
                if self.f().known_player_pids.get().at(i) == pid {
                    return true;
                }
                i += 1;
            }
        }
        return false;
    }
    pub fn skip_tutorial(&self) -> bool {
        if self.get_location().on_tutorial_island() {
            if self.in_combat() {
                self.message(&s("You cannot do that whilst fighting!"));
                return false;
            }
            if self.is_busy() {
                return false;
            }
            if self.get_cache().has_key(&s("tutorial")) {
                self.get_cache().remove(&s("tutorial"));
            }
            self.teleport_3(120, 648, false);
            self.message(&s("Skipped tutorial, welcome to Lumbridge"));
            ActionSender::send_player_on_tutorial(self);
            let player: Player = self.clone();
            self.get_world().get_server().get_game_event_handler().add(&PlayerDelayedEvent5::new(self, &player, &self.get_world(), &null(), 15000, &s("TellAboutGlobalChat")));
            return true;
        }
        return false;
    }
    pub fn get_bank_pin_opt_out(&self) -> bool {
        return self.get_cache().has_key(&s("bankpin_optout"));
    }
    pub fn get_bank_pin_opt_in(&self) -> bool {
        return self.get_cache().has_key(&s("bankpin_optin")) || self.get_cache().has_key(&s("bank_pin"));
    }
    pub fn get_bank_pin_option(&self) -> bool {
        return self.get_bank_pin_opt_in();
    }
    pub fn get_preferred_language(&self) -> PreferredLanguage {
        return self.f().preferred_language.get();
    }
    pub fn set_preferred_language(&self, language: PreferredLanguage) {
        self.get_cache().store_string_string(&s("preferredLanguage"), &language.get_locale_name());
        self.f().preferred_language.set(language);
    }
    pub fn get_text(&self, key: &Str) -> Str {
        return self.get_world().get_server().get_i18n_service().get_text_2(key, self);
    }
    pub fn get_mez(&self, key: &Str) -> Str {
        return self.get_world().get_server().get_i18n_service().get_mez(key, self);
    }
    pub fn check_and_increment_save_attempts(&self) -> bool {
        return ({ let was = self.f().save_attempts.get(); self.f().save_attempts.add(1); was }) > 3;
    }
    pub fn reset_save_attempts(&self) {
        self.f().save_attempts.set(0);
    }
    pub fn get_unlocked_skin_colours(&self) -> Array<bool> {
        return self.f().unlocked_skin_colours.get();
    }
    pub fn set_unlocked_skin_colours(&self, colours: &Array<bool>) {
        self.f().unlocked_skin_colours.set(colours.clone());
        if self.f().logged_in.get() {
            ActionSender::send_unlocked_appearances(self);
        }
    }
    pub fn desert_heat_init(&self) {
        if !self.has_elevated_priveledges() {
            self.f().desert_heat_event.set(DesertHeatEvent::new(&self.get_world(), self));
            self.get_world().get_server().get_game_event_handler().add(&self.f().desert_heat_event.get());
        }
    }
    pub fn get_equipped_chest(&self) -> Item {
        let inv: Inventory = self.get_carried_items().get_inventory();
        for item in inv.get_items().each() {
            if item.is_wielded() {
                let def: ItemDefinition = item.get_def(&self.get_world());
                if def.is_wieldable() {
                    if def.get_wield_position() == EquipmentEquipmentSlot::SLOT_PLATE_BODY.get_index() || def.get_wield_position() == EquipmentEquipmentSlot::SLOT_CHAIN_BODY.get_index() {
                        return item.clone();
                    }
                }
            }
        }
        return null();
    }
    pub fn get_equipped_legs(&self) -> Item {
        let inv: Inventory = self.get_carried_items().get_inventory();
        for item in inv.get_items().each() {
            if item.is_wielded() {
                let def: ItemDefinition = item.get_def(&self.get_world());
                if def.is_wieldable() {
                    if def.get_wield_position() == EquipmentEquipmentSlot::SLOT_PLATE_LEGS.get_index() || def.get_wield_position() == EquipmentEquipmentSlot::SLOT_SKIRT.get_index() {
                        return item.clone();
                    }
                }
            }
        }
        return null();
    }
    pub fn get_equipped_boots(&self) -> Item {
        let inv: Inventory = self.get_carried_items().get_inventory();
        for item in inv.get_items().each() {
            if item.is_wielded() {
                let def: ItemDefinition = item.get_def(&self.get_world());
                if def.is_wieldable() {
                    if def.get_wield_position() == EquipmentEquipmentSlot::SLOT_BOOTS.get_index() {
                        return item.clone();
                    }
                }
            }
        }
        return null();
    }
    pub fn get_equipped_gloves(&self) -> Item {
        let inv: Inventory = self.get_carried_items().get_inventory();
        for item in inv.get_items().each() {
            if item.is_wielded() {
                let def: ItemDefinition = item.get_def(&self.get_world());
                if def.is_wieldable() {
                    if def.get_wield_position() == EquipmentEquipmentSlot::SLOT_GLOVES.get_index() {
                        return item.clone();
                    }
                }
            }
        }
        return null();
    }
    pub fn get_equipped_helmet(&self) -> Item {
        let inv: Inventory = self.get_carried_items().get_inventory();
        for item in inv.get_items().each() {
            if item.is_wielded() {
                let def: ItemDefinition = item.get_def(&self.get_world());
                if def.is_wieldable() {
                    if def.get_wield_position() == EquipmentEquipmentSlot::SLOT_LARGE_HELMET.get_index() || def.get_wield_position() == EquipmentEquipmentSlot::SLOT_MEDIUM_HELMET.get_index() {
                        return item.clone();
                    }
                }
            }
        }
        return null();
    }
    pub fn set_scenery_morph(&self, id: i32) {
        self.f().scenery_morph.set(id);
        if id < 0 {
            let existing_object: GameObject = self.get_view_area().get_game_object(&self.get_location());
            if !existing_object.is_null() && existing_object.get_type() != 1 {
                self.reset_scenery(&existing_object);
            }
        }
    }
    pub fn reset_scenery_morph(&self) {
        if self.f().scenery_morph.get() >= 0 {
            self.set_scenery_morph(-1);
        }
    }
    pub fn reset_scenery(&self, game_object: &GameObject) {
        let object_coordinates: Point = Point::location(game_object.get_loc().get_x(), game_object.get_loc().get_y());
        let initial_object_id: i32 = game_object.get_world().get_scenery_loc(&object_coordinates).unwrap();
        if initial_object_id != game_object.get_id() {
            if initial_object_id != -1 {
                let replace_obj: GameObject = GameObject::new_5(&game_object.get_world(), &game_object.get_location(), initial_object_id, game_object.get_direction(), game_object.get_type());
                Functions::changeloc(game_object, &replace_obj);
            } else {
                game_object.get_world().unregister_game_object(game_object);
            }
        }
    }
    pub fn get_username_change_pending(&self) -> UsernameChange {
        return self.f().username_change_pending.get();
    }
    pub fn is_elligible_to_global_chat(&self) -> bool {
        let message_prefix: Str = self.get_config().f().message_prefix.get();
        if self.is_muted() {
            if !self.is_shadow_muted() {
                let mute_delay: i64 = self.get_mute_expires();
                self.message(&cat!(message_prefix, "You are ", if mute_delay == -1 { s("permanently muted") } else { cat!("temporarily muted for ", self.get_minutes_mute_left(), " minutes") }, "."));
            }
            return false;
        }
        if self.is_global_muted() {
            if !self.is_shadow_muted() {
                let global_mute_delay: i64 = self.get_cache().get_long(&s("global_mute"));
                self.message(&cat!(message_prefix, "You are ", if global_mute_delay == -1 { s("permanently muted") } else { cat!("temporarily muted for ", ((global_mute_delay - System::current_time_millis()) / 1000 / 60) as i32, " minutes") }, " from global chat."));
            }
            return false;
        }
        let mut say_delay: i64 = 0;
        if self.get_cache().has_key(&s("say_delay")) {
            say_delay = self.get_cache().get_long(&s("say_delay"));
        }
        let mut wait_time: i64 = 15000;
        if self.is_player_mod() {
            wait_time = 0;
        }
        if System::current_time_millis() - say_delay < wait_time {
            self.message(&cat!(message_prefix, "You can only send a message to global every ", wait_time / 1000, " seconds"));
            return false;
        }
        if self.get_total_level() < 150 && !self.is_player_mod() {
            self.message(&cat!("You can only send a message to global chat if you have at least ", 150, " total level."));
            self.message(&s("Type @gre@::globalchat@whi@ or @gre@::gc@whi@ for more information."));
            return false;
        }
        if self.get_location().on_tutorial_island() && !self.is_mod() {
            self.message(&s("@cya@Once you finish the tutorial, this lets you send messages to everyone on the server"));
            return false;
        }
        if self.is_baby_mode_filtered() {
            self.message(&s("Sorry, but someone we banned for breaking our rules is actively throwing a tantrum right now."));
            self.message(&cat!("New accounts are not allowed to speak until they've reached ", 0, " total level during this time."));
            return false;
        }
        if !self.get_cache().has_key(&s("accepted_global_rules")) && !self.is_player_mod() {
            self.message(&s("@cya@You must agree to the global chat rules before using global chat"));
            self.message(&s("@cya@Use the ::globalrules command to view them."));
            return false;
        }
        self.get_cache().store_string_long(&s("say_delay"), System::current_time_millis());
        return true;
    }
    pub fn get_unregister_request(&self) -> UnregisterRequest {
        return self.f().unregister_request.get();
    }
    pub fn get_unregister_event(&self) -> DelayedEvent {
        return self.f().unregister_event.get();
    }
    pub fn set_unregister_event(&self, unregister_event: &DelayedEvent) {
        self.f().unregister_event.set(unregister_event.clone());
    }
    pub fn set_unregister_request(&self, unregister_request: &UnregisterRequest) {
        self.f().unregister_request.set(unregister_request.clone());
    }
    pub fn unset_unregister_request(&self) {
        self.f().unregister_request.set(null());
    }
    pub fn has_unregister_request(&self) -> bool {
        return !self.f().unregister_request.get().is_null();
    }
    pub fn get_multi_ended_early(&self) -> bool {
        return self.f().multi_ended_early.get();
    }
    pub fn set_multi_ended_early(&self, ended_early: bool) {
        self.f().multi_ended_early.set(ended_early);
    }
    pub fn update_damage_and_blocked_damage_tracking(&self, mob: &Mob, damage: i32, blocked_damage: i32) {
        let uuid: Uuid = mob.get_uuid();
        if self.f().tracked_damage_from_mob.get().contains_key(&uuid) {
            let old_damage: i32 = self.f().tracked_damage_from_mob.get().get(&uuid).get_left().unwrap();
            let old_blocked_damage: i32 = self.f().tracked_damage_from_mob.get().get(&uuid).get_right().unwrap();
            self.f().tracked_damage_from_mob.get().put(&uuid, &Pair::of(&Some(old_damage + damage), &Some(old_blocked_damage + blocked_damage)));
        } else {
            self.f().tracked_damage_from_mob.get().put(&uuid, &Pair::of(&Some(damage), &Some(blocked_damage)));
        }
    }
    pub fn get_tracked_damage(&self, damage_inflicting_mob: &Mob) -> i32 {
        if self.f().tracked_damage_from_mob.get().contains_key(&damage_inflicting_mob.get_uuid()) {
            return self.f().tracked_damage_from_mob.get().get(&damage_inflicting_mob.get_uuid()).get_left().unwrap();
        }
        return -1;
    }
    pub fn get_tracked_blocked_damage(&self, damage_inflicting_mob: &Mob) -> i32 {
        if self.f().tracked_damage_from_mob.get().contains_key(&damage_inflicting_mob.get_uuid()) {
            return self.f().tracked_damage_from_mob.get().get(&damage_inflicting_mob.get_uuid()).get_right().unwrap();
        }
        return -1;
    }
    pub fn reset_tracked_damage_and_blocked_damage(&self, damage_inflicting_mob: &Mob) {
        self.f().tracked_damage_from_mob.get().remove(&damage_inflicting_mob.get_uuid());
    }
    pub fn can_be_reattacked(&self) -> bool {
        return self.get_ran_away_timer() + 5 <= self.get_world().get_server().get_current_tick();
    }
    pub fn set_interacting_npc(&self, npc: &Npc) {
        self.f().interacting_npc.set(npc.clone());
    }
    pub fn get_interacting_npc(&self) -> Npc {
        return self.f().interacting_npc.get();
    }
    pub fn is_baby_mode_filtered(&self) -> bool {
        return self.get_total_level() < 0;
    }
    pub fn get_last_npc_killed_id(&self) -> i32 {
        return self.f().last_npc_killed_id.get();
    }
    pub fn set_last_npc_killed_id(&self, npc_id: i32) {
        self.f().last_npc_killed_id.set(npc_id);
    }
    pub fn will_be_processed_before(&self, affected_mob: &Player) -> bool {
        for cur_pid in PidShuffler::pidProcessingOrder().get().each() {
            if cur_pid == self.get_index() {
                return true;
            }
            if cur_pid == affected_mob.get_index() {
                return false;
            }
        }
        return false;
        unreachable!()
    }
}

class! {
    pub PlayerDelayedEvent1(PlayerDelayedEvent1Fields): DelayedEvent, "com.openrsc.server.model.entity.player.Player$1" [] {
        outer: Player,
    }
    methods {
        GAME_TICK_EVENT_RUN: fn(&Obj) = |this| PlayerDelayedEvent1::of(this).run();
    }
}

impl PlayerDelayedEvent1 {
    pub fn new(outer: &Player, world: &World, owner: &Player, delay_ms: i64, descriptor: &Str) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.init(world, owner, delay_ms, descriptor);
        this
    }
    pub fn init(&self, world: &World, owner: &Player, delay_ms: i64, descriptor: &Str) {
        DelayedEvent::init(self, world, owner, delay_ms, descriptor);
    }
    pub fn run(&self) {
        self.f().outer.get().remove_skull();
    }
}

class! {
    pub PlayerDelayedEvent2(PlayerDelayedEvent2Fields): DelayedEvent, "com.openrsc.server.model.entity.player.Player$2" [] {
        outer: Player,
    }
    methods {
        GAME_TICK_EVENT_RUN: fn(&Obj) = |this| PlayerDelayedEvent2::of(this).run();
    }
}

impl PlayerDelayedEvent2 {
    pub fn new(outer: &Player, world: &World, owner: &Player, delay_ms: i64, descriptor: &Str) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.init(world, owner, delay_ms, descriptor);
        this
    }
    pub fn init(&self, world: &World, owner: &Player, delay_ms: i64, descriptor: &Str) {
        DelayedEvent::init(self, world, owner, delay_ms, descriptor);
    }
    pub fn run(&self) {
        self.f().outer.get().remove_charge();
        self.get_owner().message(&s("@red@Your magic charge fades"));
    }
}

class! {
    pub PlayerDelayedEvent3(PlayerDelayedEvent3Fields): DelayedEvent, "com.openrsc.server.model.entity.player.Player$3" [] {
        outer: Player,
    }
    methods {
        GAME_TICK_EVENT_RUN: fn(&Obj) = |this| PlayerDelayedEvent3::of(this).run();
    }
}

impl PlayerDelayedEvent3 {
    pub fn new(outer: &Player, world: &World, owner: &Player, delay_ms: i64, descriptor: &Str) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.init(world, owner, delay_ms, descriptor);
        this
    }
    pub fn init(&self, world: &World, owner: &Player, delay_ms: i64, descriptor: &Str) {
        DelayedEvent::init(self, world, owner, delay_ms, descriptor);
    }
    pub fn run(&self) {
        Mob::f(&self.get_owner()).killed.set(false);
        self.stop();
    }
}

class! {
    pub PlayerDelayedEvent4(PlayerDelayedEvent4Fields): DelayedEvent, "com.openrsc.server.model.entity.player.Player$4" [] {
        outer: Player,
        c_bed: bool,
    }
    methods {
        GAME_TICK_EVENT_RUN: fn(&Obj) = |this| PlayerDelayedEvent4::of(this).run();
    }
}

impl PlayerDelayedEvent4 {
    pub fn new(outer: &Player, c_bed: bool, world: &World, owner: &Player, delay_ms: i64, descriptor: &Str, duplication_strategy: DuplicationStrategy) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.f().c_bed.set(c_bed);
        this.init(world, owner, delay_ms, descriptor, duplication_strategy);
        this
    }
    pub fn init(&self, world: &World, owner: &Player, delay_ms: i64, descriptor: &Str, duplication_strategy: DuplicationStrategy) {
        DelayedEvent::init_5(self, world, owner, delay_ms, descriptor, duplication_strategy);
    }
    pub fn run(&self) {
        if self.get_owner().is_removed() || self.f().outer.get().f().sleep_state_fatigue.get() == 0 || !self.f().outer.get().f().sleeping.get() {
            GameTickEvent::f(self).running.set(false);
            return;
        }
        if self.f().c_bed.get() {
            self.get_owner().f().sleep_state_fatigue.sub(42000);
        } else {
            self.get_owner().f().sleep_state_fatigue.sub(8400);
        }
        if self.get_owner().f().sleep_state_fatigue.get() < 0 {
            self.get_owner().f().sleep_state_fatigue.set(0);
        }
        ActionSender::send_sleep_fatigue(&self.get_owner(), self.get_owner().f().sleep_state_fatigue.get());
    }
}

class! {
    pub PlayerDelayedEvent5(PlayerDelayedEvent5Fields): DelayedEvent, "com.openrsc.server.model.entity.player.Player$5" [] {
        outer: Player,
        c_player: Player,
    }
    methods {
        GAME_TICK_EVENT_RUN: fn(&Obj) = |this| PlayerDelayedEvent5::of(this).run();
    }
}

impl PlayerDelayedEvent5 {
    pub fn new(outer: &Player, c_player: &Player, world: &World, owner: &Player, delay_ms: i64, descriptor: &Str) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.f().c_player.set(c_player.clone());
        this.init(world, owner, delay_ms, descriptor);
        this
    }
    pub fn init(&self, world: &World, owner: &Player, delay_ms: i64, descriptor: &Str) {
        DelayedEvent::init(self, world, owner, delay_ms, descriptor);
    }
    pub fn run(&self) {
        self.f().outer.get().get_social().message_player_off_tutorial_if_they_are_eligible_for_global_chat(&self.f().c_player.get());
        self.stop();
    }
}
