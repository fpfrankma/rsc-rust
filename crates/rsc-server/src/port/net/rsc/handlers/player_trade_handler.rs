// Translated from com.openrsc.server.net.rsc.handlers.PlayerTradeHandler by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub PlayerTradeHandler(PlayerTradeHandlerFields): Obj, "com.openrsc.server.net.rsc.handlers.PlayerTradeHandler" [PayloadProcessor] {
    }
    methods {
        PAYLOAD_PROCESSOR_PROCESS_ABSTRACTSTRUCT_PLAYER: fn(&Obj, &AbstractStruct, &Player) = |this, payload, player| PlayerTradeHandler::of(this).process_abstractstruct_player(&payload.cast(), player);
    }
}

impl PlayerTradeHandler {
    pub fn busy(&self, player: &Player) -> bool {
        return player.is_busy() || player.is_ranging() || player.accessing_bank() || player.get_duel().is_duel_active() || player.in_combat();
    }
    pub fn process_abstractstruct_player(&self, payload: &PlayerTradeStruct, player: &Player) {
        let mut affected_player: Player = null();
        if self.busy(player) {
            player.get_trade().reset_all();
            return;
        }
        player.interrupt_plugins();
        let opcode: OpcodeIn = payload.get_opcode().cast::<OpcodeIn>();
        if opcode.is_null() {
            return;
        }
        match opcode.checked() {
            OpcodeIn::PLAYER_INIT_TRADE_REQUEST => {
                if !player.get_world().is_null() {
                    affected_player = player.get_world().get_player(payload.f().target_player_id.get());
                }
                if affected_player.is_null() {
                    return;
                }
                if affected_player.get_trade().is_trade_active() {
                    player.message(&s("That person is already trading"));
                    return;
                }
                if affected_player.get_duel().is_duel_active() || player.get_trade().is_trade_active() {
                    player.get_trade().reset_all();
                    return;
                }
                if player.obj().equals(&affected_player.obj()) {
                    player.set_suspicious_player(true, &s("player trading themselves"));
                    player.get_trade().reset_all();
                    return;
                }
                let block_all: bool = (affected_player.get_settings().get_privacy_setting(PlayerSettings::PRIVACY_BLOCK_TRADE_REQUESTS, false) as i32) == PlayerSettingsBlockingMode::All.id();
                let block_non_friends: bool = (affected_player.get_settings().get_privacy_setting(PlayerSettings::PRIVACY_BLOCK_TRADE_REQUESTS, false) as i32) == PlayerSettingsBlockingMode::NonFriends.id();
                if (block_all || block_non_friends && !affected_player.get_social().is_friends_with(player.get_username_hash()) || affected_player.get_social().is_ignoring(player.get_username_hash())) && !player.is_mod() {
                    return;
                }
                if !affected_player.within_range_point_int(&player.get_location(), 4) {
                    player.message(&s("I'm not near enough"));
                    player.get_trade().reset_all();
                    return;
                }
                if !PathValidation::check_path(&player.get_world(), &player.get_location(), &affected_player.get_location()) {
                    player.message(&s("There is an obstacle in the way"));
                    player.get_trade().reset_all();
                    player.reset_path();
                    return;
                }
                player.get_trade().set_trade_recipient(&affected_player);
                if !player.get_trade().is_trade_active() && !affected_player.get_trade().get_trade_recipient().is_null() && affected_player.get_trade().get_trade_recipient().obj().equals(&player.obj()) && !affected_player.get_trade().is_trade_active() {
                    player.get_trade().set_trade_active(true);
                    player.reset_path();
                    player.reset_all_except_trading();
                    affected_player.get_trade().set_trade_active(true);
                    affected_player.reset_path();
                    affected_player.reset_all_except_trading();
                    ActionSender::send_trade_window_open(player);
                    ActionSender::send_trade_window_open(&affected_player);
                    let mut warn_player_no_confirm: bool = false;
                    let mut warn_player_confirm: bool = false;
                    let mut warn_other_player_no_confirm: bool = false;
                    let mut warn_other_player_confirm: bool = false;
                    warn_player_no_confirm = false;
                    warn_player_confirm = !player.get_client_limitations().f().supports_confirm_trade.get();
                    warn_other_player_no_confirm = false;
                    warn_other_player_confirm = !affected_player.get_client_limitations().f().supports_confirm_trade.get();
                    {
                        let mut time_since: i32 = 0;
                        let mut time_remain: i32 = 0;
                        if warn_player_confirm == warn_other_player_confirm {
                        } else if warn_player_confirm {
                            ActionSender::send_message(player, &s("Reminder: This world requires confirm trades"));
                            ActionSender::send_message(player, &s("Other player may only finish trade if they use ::oldtrade"));
                            if !affected_player.has_no_trade_confirm_1(1) {
                                ActionSender::send_message(&affected_player, &s("The other player will not be able to complete trade"));
                                ActionSender::send_message(&affected_player, &s("To overcome this use ::oldtrade to temporary disable confirm trade"));
                            } else {
                                time_since = ((System::current_time_millis() - affected_player.get_no_trade_confirm_time()) / 60000) as i32;
                                time_remain = i32::max(1, 5 - time_since);
                                ActionSender::send_message(&affected_player, &s("The other player cannot confirm trades"));
                                ActionSender::send_message(&affected_player, &cat!("You still have ", time_remain, " minutes for no confirm trade"));
                                ActionSender::send_message(&affected_player, &s("You can renew the time with ::oldtrade"));
                            }
                        } else if warn_other_player_confirm {
                            ActionSender::send_message(&affected_player, &s("Reminder: This world requires confirm trades"));
                            ActionSender::send_message(&affected_player, &s("Other player may only finish trade if they use ::oldtrade"));
                            if !player.has_no_trade_confirm_1(1) {
                                ActionSender::send_message(player, &s("The other player will not be able to complete trade"));
                                ActionSender::send_message(player, &s("To overcome this use ::oldtrade to temporary disable confirm trade"));
                            } else {
                                time_since = ((System::current_time_millis() - player.get_no_trade_confirm_time()) / 60000) as i32;
                                time_remain = i32::max(1, 5 - time_since);
                                ActionSender::send_message(player, &s("The other player cannot confirm trades"));
                                ActionSender::send_message(player, &cat!("You still have ", time_remain, " minutes for no confirm trade"));
                                ActionSender::send_message(player, &s("You can renew the time with ::oldtrade"));
                            }
                        }
                    }
                } else {
                    ActionSender::send_message_6(player, &null(), MessageType::INVENTORY, &(if affected_player.get_trade().is_trade_active() { cat!(affected_player.get_username(), " is already in a trade") } else { s("Sending trade request") }), 0, &null());
                    ActionSender::send_message_6(&affected_player, player, MessageType::INVENTORY, &cat!(player.get_username(), ": wishes to trade with you"), 0, &null());
                }
            }
            OpcodeIn::PLAYER_ACCEPTED_INIT_TRADE_REQUEST => {
                affected_player = player.get_trade().get_trade_recipient();
                if affected_player.is_null() || self.busy(&affected_player) || !player.get_trade().is_trade_active() || !affected_player.get_trade().is_trade_active() {
                    player.set_suspicious_player(true, &s("accepted trade isn't active or affected player is null or busy"));
                    player.get_trade().reset_all();
                    return;
                }
                let own_accepted: bool = player.get_client_limitations().f().supports_confirm_trade.get() || payload.f().trade_accepted.get() == 1;
                player.get_trade().set_trade_accepted(own_accepted);
                ActionSender::send_trade_accept_update(&affected_player);
                let will_player_no_confirm: bool = !player.get_client_limitations().f().supports_confirm_trade.get() || player.has_no_trade_confirm();
                let will_other_player_no_confirm: bool = !affected_player.get_client_limitations().f().supports_confirm_trade.get() || affected_player.has_no_trade_confirm();
                if affected_player.get_trade().is_trade_accepted() {
                    if player.get_client_limitations().f().supports_confirm_trade.get() && affected_player.get_client_limitations().f().supports_confirm_trade.get() {
                        ActionSender::send_second_trade_screen(player);
                        ActionSender::send_second_trade_screen(&affected_player);
                    } else if will_player_no_confirm == will_other_player_no_confirm && will_player_no_confirm {
                        self.perform_trade(player, &affected_player);
                    } else {
                        player.get_trade().reset_all();
                        affected_player.get_trade().reset_all();
                        player.message(&s("Trade could not complete"));
                        affected_player.message(&s("Trade could not complete"));
                    }
                }
            }
            OpcodeIn::PLAYER_ADDED_ITEMS_TO_TRADE_OFFER => {
                affected_player = player.get_trade().get_trade_recipient();
                if affected_player.is_null() || self.busy(&affected_player) || !player.get_trade().is_trade_active() || !affected_player.get_trade().is_trade_active() || player.get_trade().is_trade_accepted() && affected_player.get_trade().is_trade_accepted() || player.get_trade().is_trade_confirm_accepted() || affected_player.get_trade().is_trade_confirm_accepted() {
                    player.set_suspicious_player(true, &s("offered item player isn't active or affected player is null or busy"));
                    player.get_trade().reset_all();
                    return;
                }
                if player.get_trade().is_trade_accepted() {
                    player.get_trade().set_trade_accepted(false);
                    ActionSender::send_own_trade_accept_update(player);
                }
                if affected_player.get_trade().is_trade_accepted() {
                    affected_player.get_trade().set_trade_accepted(false);
                    ActionSender::send_own_trade_accept_update(&affected_player);
                }
                player.get_trade().set_trade_confirm_accepted(false);
                affected_player.get_trade().set_trade_confirm_accepted(false);
                player.get_trade().reset_offer();
                let item_count: i32 = i32::min(payload.f().trade_count.get(), 12);
                for i in 0..item_count {
                    let item: Item = Item::new_3(payload.f().trade_catalog_i_ds.get().at(i), payload.f().trade_amounts.get().at(i), payload.f().trade_noted.get().at(i));
                    if item.get_amount() < 1 {
                        player.set_suspicious_player(true, &Str::format(&s("trading invalid amount of itemId: %d"), &arr!([item.get_catalog_id().obj()])));
                        player.set_requires_offer_update(true);
                        continue;
                    }
                    if item.get_noted() {
                        player.message(&s("Notes can no longer be traded with other players."));
                        player.message(&s("You may either deposit it in the bank or sell to a shop instead."));
                        player.set_requires_offer_update(true);
                        continue;
                    }
                    if item.get_def(&player.get_world()).is_untradable() {
                        player.message(&s("This object cannot be traded with other players"));
                        player.set_requires_offer_update(true);
                        continue;
                    }
                    if item.get_catalog_id() > affected_player.get_client_limitations().f().max_item_id.get() {
                        player.message(&s("The other player is unable to receive the offered object"));
                        player.set_requires_offer_update(true);
                        continue;
                    }
                    if item.get_catalog_id() > player.get_client_limitations().f().max_item_id.get() {
                        player.message(&s("You don't even know what that is...!"));
                        player.message(&s("Definitely update your client before trying to trade that item."));
                        continue;
                    }
                    if item.get_def(&player.get_world()).is_members_only() && !player.get_config().f().member_world.get() {
                        player.set_requires_offer_update(true);
                        continue;
                    }
                    if CertUtil::is_cert(item.get_catalog_id()) && (player.get_cert_opt_out() || affected_player.get_cert_opt_out()) {
                        if player.get_cert_opt_out() {
                            player.message(&s("You have opted out of trading certs with other players"));
                        }
                        if affected_player.get_cert_opt_out() {
                            player.message(&s("The other player has opted out of trading certs with players"));
                        }
                        player.set_requires_offer_update(true);
                        continue;
                    }
                    let inv_count: i32 = player.get_carried_items().get_inventory().count_id_2(item.get_catalog_id(), &Optional::of(&Some(item.get_noted())));
                    let trade_count: i32 = player.get_trade().get_trade_offer().count_id(item.get_catalog_id());
                    if item.get_amount() > inv_count - trade_count {
                        player.set_suspicious_player(true, &Str::format(&s("trading insufficient amount of itemId: %d"), &arr!([item.get_catalog_id().obj()])));
                        player.get_trade().reset_all();
                        return;
                    }
                    player.get_trade().add_to_offer(&item);
                }
                affected_player.set_requires_offer_update(true);
                player.set_requires_offer_update(true);
            }
            OpcodeIn::PLAYER_DECLINED_TRADE => {
                affected_player = player.get_trade().get_trade_recipient();
                if affected_player.is_null() || self.busy(&affected_player) || !player.get_trade().is_trade_active() || !affected_player.get_trade().is_trade_active() {
                    player.set_suspicious_player(true, &s("declined trade isn't active or affected player is null or busy"));
                    player.get_trade().reset_all();
                    return;
                }
                affected_player.message(&s("Other player has declined trade"));
                player.get_trade().reset_all();
            }
            OpcodeIn::PLAYER_ACCEPTED_TRADE => {
                affected_player = player.get_trade().get_trade_recipient();
                if affected_player.is_null() || self.busy(&affected_player) || !player.get_trade().is_trade_active() || !affected_player.get_trade().is_trade_active() || !player.get_trade().is_trade_accepted() || !affected_player.get_trade().is_trade_accepted() {
                    player.set_suspicious_player(true, &s("confirm trade isn't active or affected player is null or busy"));
                    player.get_trade().reset_all();
                    return;
                }
                player.get_trade().set_trade_confirm_accepted(true);
                if affected_player.get_trade().is_trade_confirm_accepted() {
                    self.perform_trade(player, &affected_player);
                }
            }
            _ => {
                return;
            }
        }
    }
    pub fn perform_trade(&self, player: &Player, affected_player: &Player) {
        let my_offer: List<Item> = player.get_trade().get_trade_offer().get_items();
        let their_offer: List<Item> = affected_player.get_trade().get_trade_offer().get_items();
        let mut update_own_appearance: bool = false;
        let mut update_other_appearance: bool = false;
        {
            {
                let my_required_slots: i32 = player.get_carried_items().get_inventory().get_required_slots_list(&their_offer);
                let my_available_slots: i32 = 30 - player.get_carried_items().get_inventory().size() + player.get_carried_items().get_inventory().get_freed_slots_list(&my_offer);
                let their_required_slots: i32 = affected_player.get_carried_items().get_inventory().get_required_slots_list(&my_offer);
                let their_available_slots: i32 = 30 - affected_player.get_carried_items().get_inventory().size() + affected_player.get_carried_items().get_inventory().get_freed_slots_list(&their_offer);
                if their_required_slots > their_available_slots {
                    player.message(&s("Other player doesn't have enough inventory space to receive the objects"));
                    affected_player.message(&s("You don't have enough inventory space to receive the objects"));
                    player.get_trade().reset_all();
                    return;
                }
                if my_required_slots > my_available_slots {
                    player.message(&s("You don't have enough inventory space to receive the objects"));
                    affected_player.message(&s("Other player doesn't have enough inventory space to receive the objects"));
                    player.get_trade().reset_all();
                    return;
                }
                if player.get_world().get_player_long(DataConversions::username_to_hash(&player.get_username())).is_null() || affected_player.get_world().get_player_long(DataConversions::username_to_hash(&affected_player.get_username())).is_null() {
                    return;
                }
                for item in my_offer.each() {
                    let mut affected_item: Item = player.get_carried_items().get_inventory().get_item(&item);
                    if affected_item.is_null() {
                        player.set_suspicious_player(true, &s("trade item is null"));
                        player.get_trade().reset_all();
                        return;
                    }
                    let inventory_def: ItemDefinition = affected_item.get_def(&player.get_world());
                    if affected_item.is_wielded() {
                        player.get_carried_items().get_equipment().unequip_item(&UnequipRequest::new_4(player, &affected_item, UnequipRequestRequestType::CHECK_IF_EQUIPMENT_TAB, Some(false)));
                        update_own_appearance = true;
                    }
                    let amount: i32 = i32::min(affected_item.get_amount(), item.get_amount());
                    affected_item = Item::new_4(affected_item.get_catalog_id(), amount, affected_item.get_noted(), affected_item.get_item_id());
                    player.get_carried_items().get_inventory().remove_3(&affected_item, true, inventory_def.is_stackable() || affected_item.get_noted());
                }
                for item in their_offer.each() {
                    let mut affected_item: Item = affected_player.get_carried_items().get_inventory().get_item(&item);
                    if affected_item.is_null() {
                        affected_player.set_suspicious_player(true, &s("other trade item is null"));
                        player.get_trade().reset_all();
                        return;
                    }
                    let inventory_def: ItemDefinition = affected_item.get_def(&player.get_world());
                    if affected_item.is_wielded() {
                        affected_player.get_carried_items().get_equipment().unequip_item(&UnequipRequest::new_4(affected_player, &affected_item, UnequipRequestRequestType::CHECK_IF_EQUIPMENT_TAB, Some(false)));
                        update_other_appearance = true;
                    }
                    let amount: i32 = i32::min(affected_item.get_amount(), item.get_amount());
                    affected_item = Item::new_4(affected_item.get_catalog_id(), amount, affected_item.get_noted(), affected_item.get_item_id());
                    affected_player.get_carried_items().get_inventory().remove_3(&affected_item, true, inventory_def.is_stackable() || affected_item.get_noted());
                }
                if update_own_appearance {
                    player.get_world().get_server().get_game_event_handler().add(&PlayerTradeHandlerDelayedEvent1::new(self, &player.get_world(), player, 640, &s("Update Appearance")));
                }
                if update_other_appearance {
                    affected_player.get_world().get_server().get_game_event_handler().add(&PlayerTradeHandlerDelayedEvent2::new(self, &affected_player.get_world(), affected_player, 640, &s("Update Appearance")));
                }
                for mut item in my_offer.each() {
                    if affected_player.get_world().get_player_long(DataConversions::username_to_hash(&affected_player.get_username())).is_null() {
                        break;
                    }
                    item = Item::new_3(item.get_catalog_id(), item.get_amount(), item.get_noted());
                    affected_player.get_carried_items().get_inventory().add(&item);
                }
                for mut item in their_offer.each() {
                    if player.get_world().get_player_long(DataConversions::username_to_hash(&player.get_username())).is_null() {
                        break;
                    }
                    item = Item::new_3(item.get_catalog_id(), item.get_amount(), item.get_noted());
                    player.get_carried_items().get_inventory().add(&item);
                }
                player.save();
                affected_player.save();
                player.message(&s("Trade completed successfully"));
                affected_player.message(&s("Trade completed successfully"));
                player.get_trade().reset_all();
                affected_player.get_trade().reset_all();
            }
        }
    }
}

class! {
    pub PlayerTradeHandlerDelayedEvent1(PlayerTradeHandlerDelayedEvent1Fields): DelayedEvent, "com.openrsc.server.net.rsc.handlers.PlayerTradeHandler$1" [] {
        outer: PlayerTradeHandler,
    }
    methods {
        GAME_TICK_EVENT_RUN: fn(&Obj) = |this| PlayerTradeHandlerDelayedEvent1::of(this).run();
    }
}

impl PlayerTradeHandlerDelayedEvent1 {
    pub fn new(outer: &PlayerTradeHandler, world: &World, owner: &Player, delay_ms: i64, descriptor: &Str) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.init(world, owner, delay_ms, descriptor);
        this
    }
    pub fn init(&self, world: &World, owner: &Player, delay_ms: i64, descriptor: &Str) {
        DelayedEvent::init(self, world, owner, delay_ms, descriptor);
    }
    pub fn run(&self) {
        self.get_owner().get_update_flags().set_appearance_changed(true);
        self.stop();
    }
}

class! {
    pub PlayerTradeHandlerDelayedEvent2(PlayerTradeHandlerDelayedEvent2Fields): DelayedEvent, "com.openrsc.server.net.rsc.handlers.PlayerTradeHandler$2" [] {
        outer: PlayerTradeHandler,
    }
    methods {
        GAME_TICK_EVENT_RUN: fn(&Obj) = |this| PlayerTradeHandlerDelayedEvent2::of(this).run();
    }
}

impl PlayerTradeHandlerDelayedEvent2 {
    pub fn new(outer: &PlayerTradeHandler, world: &World, owner: &Player, delay_ms: i64, descriptor: &Str) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.init(world, owner, delay_ms, descriptor);
        this
    }
    pub fn init(&self, world: &World, owner: &Player, delay_ms: i64, descriptor: &Str) {
        DelayedEvent::init(self, world, owner, delay_ms, descriptor);
    }
    pub fn run(&self) {
        self.get_owner().get_update_flags().set_appearance_changed(true);
        self.stop();
    }
}
