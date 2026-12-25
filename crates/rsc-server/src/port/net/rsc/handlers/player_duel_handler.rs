// Translated from com.openrsc.server.net.rsc.handlers.PlayerDuelHandler by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub PlayerDuelHandler(PlayerDuelHandlerFields): Obj, "com.openrsc.server.net.rsc.handlers.PlayerDuelHandler" [PayloadProcessor] {
    }
    methods {
        PAYLOAD_PROCESSOR_PROCESS_ABSTRACTSTRUCT_PLAYER: fn(&Obj, &AbstractStruct, &Player) = |this, payload, player| PlayerDuelHandler::of(this).process_abstractstruct_player(&payload.cast(), player);
    }
}

impl PlayerDuelHandler {
    pub fn busy(&self, player: &Player) -> bool {
        return player.in_combat() || player.is_busy() || player.is_ranging() || player.accessing_bank() || player.get_trade().is_trade_active();
    }
    pub fn process_abstractstruct_player(&self, payload: &PlayerDuelStruct, player: &Player) {
        let mut affected_player: Player = player.get_duel().get_duel_recipient();
        if player.same(&affected_player) {
            self.unset_options(player);
            self.unset_options(&affected_player);
            return;
        }
        if !player.get_world().get_server().get_config().f().member_world.get() {
            self.unset_options(player);
            self.unset_options(&affected_player);
            return;
        }
        if player.get_duel().is_duel_confirm_accepted() && !affected_player.is_null() && affected_player.get_duel().is_duel_confirm_accepted() {
            return;
        }
        if self.busy(player) || player.get_location().in_wilderness() {
            self.unset_options(player);
            self.unset_options(&affected_player);
            return;
        }
        if player.get_location().in_mod_room() {
            player.message(&s("You cannot duel in here!"));
            self.unset_options(player);
            self.unset_options(&affected_player);
            return;
        }
        let opcode: OpcodeIn = payload.get_opcode().cast::<OpcodeIn>();
        if opcode.is_null() {
            return;
        }
        match opcode.checked() {
            OpcodeIn::PLAYER_DUEL => {
                let player_index: i32 = payload.f().target_player_id.get();
                affected_player = player.get_world().get_player(player_index);
                if affected_player.is_null() || affected_player.get_duel().is_duel_active() || !player.within_range_entity_int(&affected_player, 8) || player.get_duel().is_duel_active() {
                    player.get_duel().set_duel_recipient(&null());
                    player.get_duel().reset_all();
                    return;
                }
                let block_all: bool = (affected_player.get_settings().get_privacy_setting(PlayerSettings::PRIVACY_BLOCK_DUEL_REQUESTS, false) as i32) == PlayerSettingsBlockingMode::All.id();
                let block_non_friends: bool = (affected_player.get_settings().get_privacy_setting(PlayerSettings::PRIVACY_BLOCK_DUEL_REQUESTS, false) as i32) == PlayerSettingsBlockingMode::NonFriends.id();
                if (block_all || block_non_friends && !affected_player.get_social().is_friends_with(player.get_username_hash()) || affected_player.get_social().is_ignoring(player.get_username_hash())) && !player.is_mod() {
                    return;
                }
                if !affected_player.within_range_point_int(&player.get_location(), 4) || !player.can_reach(&affected_player) {
                    player.message(&s("I'm not near enough"));
                    player.get_duel().reset_all();
                    return;
                }
                if !PathValidation::check_path(&player.get_world(), &player.get_location(), &affected_player.get_location()) {
                    player.message(&s("There is an obstacle in the way"));
                    player.get_duel().reset_all();
                    return;
                }
                player.get_duel().set_duel_recipient(&affected_player);
                if !player.get_duel().is_duel_active() && !affected_player.get_duel().get_duel_recipient().is_null() && affected_player.get_duel().get_duel_recipient().obj().equals(&player.obj()) && !affected_player.get_duel().is_duel_active() {
                    player.reset_path();
                    player.get_duel().set_duel_active(true);
                    player.get_duel().clear_duel_options();
                    player.reset_all_except_dueling();
                    affected_player.reset_path();
                    affected_player.get_duel().set_duel_active(true);
                    affected_player.get_duel().clear_duel_options();
                    affected_player.reset_all_except_dueling();
                    ActionSender::send_duel_window_open(player);
                    ActionSender::send_duel_window_open(&affected_player);
                } else {
                    ActionSender::send_message_6(player, &null(), MessageType::INVENTORY, &(if affected_player.get_duel().is_duel_active() { cat!(affected_player.get_username(), " is already in a duel") } else { s("Sending duel request") }), 0, &null());
                    ActionSender::send_message_6(&affected_player, &null(), MessageType::INVENTORY, &cat!(player.get_username(), " ", Formulae::get_lvl_diff_colour(affected_player.get_combat_level() - player.get_combat_level()), "(level-", player.get_combat_level(), ")@whi@ wishes to duel with you"), player.get_icon(), &null());
                }
            }
            OpcodeIn::DUEL_FIRST_ACCEPTED => {
                affected_player = player.get_duel().get_duel_recipient();
                if affected_player.is_null() || self.busy(&affected_player) || !player.get_duel().is_duel_active() || !affected_player.get_duel().is_duel_active() {
                    player.set_suspicious_player(true, &s("duel accepted null or busy player"));
                    player.get_duel().reset_all();
                    return;
                }
                player.get_duel().set_duel_accepted(true);
                ActionSender::send_own_duel_accept_update(player);
                ActionSender::send_opponent_duel_accept_update(&affected_player);
                if affected_player.get_duel().is_duel_accepted() {
                    ActionSender::send_duel_confirm_screen(player);
                    ActionSender::send_duel_confirm_screen(&affected_player);
                }
            }
            OpcodeIn::DUEL_SECOND_ACCEPTED => {
                affected_player = player.get_duel().get_duel_recipient();
                if affected_player.is_null() || self.busy(&affected_player) || !player.get_duel().is_duel_active() || !affected_player.get_duel().is_duel_active() || !player.get_duel().is_duel_accepted() || !affected_player.get_duel().is_duel_accepted() {
                    player.set_suspicious_player(true, &s("duel confirmed null or busy player"));
                    player.get_duel().reset_all();
                    return;
                }
                player.get_duel().set_duel_confirm_accepted(true);
                if affected_player.get_duel().is_duel_confirm_accepted() {
                    ActionSender::send_duel_window_close(player);
                    ActionSender::send_duel_window_close(&affected_player);
                    player.message(&s("Commencing Duel!"));
                    affected_player.message(&s("Commencing Duel!"));
                    player.reset_all_except_dueling();
                    affected_player.reset_all_except_dueling();
                    if !player.get_duel().check_duel_items() || !affected_player.get_duel().check_duel_items() {
                        player.reset_all();
                        affected_player.reset_all();
                        player.set_suspicious_player(true, &s("duel without appropriate items in inventory"));
                        affected_player.set_suspicious_player(true, &s("duel without appropriate items in inventory"));
                        return;
                    }
                    if player.get_duel().get_duel_setting(3) {
                        {
                            for item in player.get_carried_items().get_inventory().get_items().each() {
                                if item.is_wielded() {
                                    player.get_carried_items().get_equipment().unequip_item(&UnequipRequest::new_4(player, &item, UnequipRequestRequestType::FROM_INVENTORY, Some(false)));
                                }
                            }
                        }
                        {
                            for item in affected_player.get_carried_items().get_inventory().get_items().each() {
                                if item.is_wielded() {
                                    affected_player.get_carried_items().get_equipment().unequip_item(&UnequipRequest::new_4(player, &item, UnequipRequestRequestType::FROM_INVENTORY, Some(false)));
                                }
                            }
                        }
                        ActionSender::send_sound(player, &s("click"));
                        ActionSender::send_inventory(player);
                        ActionSender::send_equipment_stats(player);
                        ActionSender::send_sound(&affected_player, &s("click"));
                        ActionSender::send_inventory(&affected_player);
                        ActionSender::send_equipment_stats(&affected_player);
                    }
                    if player.get_duel().get_duel_setting(2) {
                        player.get_prayers().reset_prayers();
                        affected_player.get_prayers().reset_prayers();
                    }
                    player.set_busy(true);
                    affected_player.set_busy(true);
                    player.walk_to_entity(affected_player.get_x(), affected_player.get_y());
                    player.set_walk_to_action(&PlayerDuelHandlerWalkToMobAction1::new(self, player, &affected_player, 1));
                }
            }
            OpcodeIn::DUEL_DECLINED => {
                affected_player = player.get_duel().get_duel_recipient();
                if affected_player.is_null() || self.busy(&affected_player) || !player.get_duel().is_duel_active() || !affected_player.get_duel().is_duel_active() {
                    player.set_suspicious_player(true, &s("duel player null or not duel active"));
                    player.get_duel().reset_all();
                    return;
                }
                affected_player.message(&s("Other player left duel screen"));
                player.get_duel().reset_all();
            }
            OpcodeIn::DUEL_OFFER_ITEM => {
                affected_player = player.get_duel().get_duel_recipient();
                if affected_player.is_null() || self.busy(&affected_player) || !player.get_duel().is_duel_active() || !affected_player.get_duel().is_duel_active() || player.get_duel().is_duel_accepted() && affected_player.get_duel().is_duel_accepted() || player.get_duel().is_duel_confirm_accepted() || affected_player.get_duel().is_duel_confirm_accepted() {
                    player.set_suspicious_player(true, &s("receive offered item duel player null or not duel active"));
                    player.get_duel().reset_all();
                    return;
                }
                player.get_duel().set_duel_accepted(false);
                player.get_duel().set_duel_confirm_accepted(false);
                affected_player.get_duel().set_duel_accepted(false);
                affected_player.get_duel().set_duel_confirm_accepted(false);
                player.get_duel().reset_duel_offer();
                let item_count: i32 = i32::min(payload.f().duel_count.get(), 8);
                for i in 0..item_count {
                    let item: Item = Item::new_3(payload.f().duel_catalog_i_ds.get().at(i), payload.f().duel_amounts.get().at(i), payload.f().duel_noted.get().at(i));
                    if item.get_amount() < 1 {
                        player.set_suspicious_player(true, &Str::format(&s("staking invalid amount of itemId: %d"), &arr!([item.get_catalog_id().obj()])));
                        continue;
                    }
                    if item.get_noted() {
                        player.message(&s("Notes can no longer be staked with other players."));
                        player.message(&s("You may either deposit it in the bank or sell to a shop instead."));
                        ActionSender::send_duel_opponent_items(player);
                        continue;
                    }
                    if item.get_def(&player.get_world()).is_untradable() {
                        player.message(&s("This object cannot be added to a duel offer"));
                        ActionSender::send_duel_opponent_items(player);
                        continue;
                    }
                    if item.get_catalog_id() > affected_player.get_client_limitations().f().max_item_id.get() {
                        player.message(&s("The other player is unable to receive the staked object"));
                        ActionSender::send_duel_opponent_items(player);
                        continue;
                    }
                    if CertUtil::is_cert(item.get_catalog_id()) && (player.get_cert_opt_out() || affected_player.get_cert_opt_out()) {
                        if player.get_cert_opt_out() {
                            player.message(&s("You have opted out of dueling certs with other players"));
                        }
                        if affected_player.get_cert_opt_out() {
                            player.message(&s("The other player has opted out of dueling certs with players"));
                        }
                        ActionSender::send_duel_opponent_items(player);
                        continue;
                    }
                    if item.get_def(&player.get_world()).get_name().to_lower_case().contains(&s("-rune")) && !player.get_duel().get_duel_setting(1) {
                        player.get_duel().set_duel_setting(1, true);
                        affected_player.get_duel().set_duel_setting(1, true);
                        player.message(&s("When runes are staked, magic can't be used during the duel"));
                        affected_player.message(&s("When runes are staked, magic can't be used during the duel"));
                        ActionSender::send_duel_setting_update(player);
                        ActionSender::send_duel_setting_update(&affected_player);
                        continue;
                    }
                    let inv_count: i32 = player.get_carried_items().get_inventory().count_id_2(item.get_catalog_id(), &Optional::of(&Some(item.get_noted())));
                    let duel_count: i32 = player.get_duel().get_duel_offer().count_id(item.get_catalog_id());
                    if item.get_amount() > inv_count - duel_count {
                        player.set_suspicious_player(true, &Str::format(&s("staking insufficient amount of itemId: %d"), &arr!([item.get_catalog_id().obj()])));
                        player.get_duel().reset_all();
                        return;
                    }
                    player.get_duel().add_to_duel_offer(&item);
                }
                ActionSender::send_duel_opponent_items(&affected_player);
                ActionSender::send_duel_opponent_items(player);
            }
            OpcodeIn::DUEL_FIRST_SETTINGS_CHANGED => {
                affected_player = player.get_duel().get_duel_recipient();
                if affected_player.is_null() || self.busy(&affected_player) || !player.get_duel().is_duel_active() || !affected_player.get_duel().is_duel_active() || player.get_duel().is_duel_confirm_accepted() && affected_player.get_duel().is_duel_confirm_accepted() || player.get_duel().is_duel_confirm_accepted() || affected_player.get_duel().is_duel_confirm_accepted() {
                    player.set_suspicious_player(true, &s("set duel options not confirmed or null player"));
                    player.get_duel().reset_all();
                    return;
                }
                player.get_duel().set_duel_confirm_accepted(false);
                player.get_duel().set_duel_accepted(false);
                affected_player.get_duel().set_duel_confirm_accepted(false);
                affected_player.get_duel().set_duel_accepted(false);
                let settings: Array<i32> = arr!([payload.f().disallow_retreat.get(), payload.f().disallow_magic.get(), payload.f().disallow_prayer.get(), payload.f().disallow_weapons.get()]);
                for i in 0..4 {
                    let b: bool = ((settings.at(i) as i8) as i32) == 1;
                    player.get_duel().set_duel_setting(i, b);
                    affected_player.get_duel().set_duel_setting(i, b);
                }
                {
                    for item in player.get_duel().get_duel_offer().get_items().each() {
                        if item.get_def(&player.get_world()).get_name().to_lower_case().contains(&s("-rune")) && !player.get_duel().get_duel_setting(1) {
                            player.get_duel().set_duel_setting(1, true);
                            affected_player.get_duel().set_duel_setting(1, true);
                            player.message(&s("When runes are staked, magic can't be used during the duel"));
                            affected_player.message(&s("When runes are staked, magic can't be used during the duel"));
                        }
                    }
                }
                {
                    for item in affected_player.get_duel().get_duel_offer().get_items().each() {
                        if item.get_def(&player.get_world()).get_name().to_lower_case().contains(&s("-rune")) && !player.get_duel().get_duel_setting(1) {
                            player.get_duel().set_duel_setting(1, true);
                            affected_player.get_duel().set_duel_setting(1, true);
                            player.message(&s("When runes are staked, magic can't be used during the duel"));
                            affected_player.message(&s("When runes are staked, magic can't be used during the duel"));
                        }
                    }
                }
                ActionSender::send_duel_setting_update(player);
                ActionSender::send_duel_setting_update(&affected_player);
            }
            _ => {
            }
        }
    }
    pub fn unset_options(&self, player: &Player) {
        if player.is_null() {
            return;
        }
        player.get_duel().reset_all();
    }
}

class! {
    pub PlayerDuelHandlerWalkToMobAction1(PlayerDuelHandlerWalkToMobAction1Fields): WalkToMobAction, "com.openrsc.server.net.rsc.handlers.PlayerDuelHandler$1" [] {
        outer: PlayerDuelHandler,
    }
    methods {
        WALK_TO_ACTION_EXECUTE_INTERNAL: fn(&Obj) = |this| PlayerDuelHandlerWalkToMobAction1::of(this).execute_internal();
    }
}

impl PlayerDuelHandlerWalkToMobAction1 {
    pub fn new(outer: &PlayerDuelHandler, owner: &Player, mob: &Mob, radius: i32) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.init(owner, mob, radius);
        this
    }
    pub fn init(&self, owner: &Player, mob: &Mob, radius: i32) {
        WalkToMobAction::init(self, owner, mob, radius);
    }
    pub fn execute_internal(&self) {
        let affected_player: Player = WalkToMobAction::f(self).mob.get().cast::<Player>();
        self.get_player().set_busy(false);
        affected_player.set_busy(false);
        self.get_player().reset_path();
        if !self.get_player().can_reach(&affected_player) {
            self.get_player().get_duel().reset_all();
            return;
        }
        affected_player.reset_path();
        self.get_player().reset_all_except_dueling();
        affected_player.reset_all_except_dueling();
        self.get_player().set_location_2(&affected_player.get_location(), false);
        self.get_player().set_sprite(9);
        self.get_player().set_opponent(&WalkToMobAction::f(self).mob.get());
        self.get_player().set_combat_timer();
        affected_player.set_sprite(8);
        affected_player.set_opponent(&self.get_player());
        affected_player.set_combat_timer();
        let mut attacker: Player = null();
        let mut opponent: Player = null();
        if self.get_player().get_combat_level() > affected_player.get_combat_level() {
            attacker = affected_player.clone();
            opponent = self.get_player();
        } else if affected_player.get_combat_level() > self.get_player().get_combat_level() {
            attacker = self.get_player();
            opponent = affected_player.clone();
        } else if DataConversions::random(0, 1) == 1 {
            attacker = self.get_player();
            opponent = affected_player.clone();
        } else {
            attacker = affected_player.clone();
            opponent = self.get_player();
        }
        attacker.get_duel().set_duel_active(true);
        opponent.get_duel().set_duel_active(true);
        let combat_event: CombatEvent = CombatEvent::new(&self.get_player().get_world(), &attacker, &opponent);
        attacker.set_combat_event(&combat_event);
        opponent.set_combat_event(&combat_event);
        self.get_player().get_world().get_server().get_game_event_handler().add(&combat_event);
    }
}
