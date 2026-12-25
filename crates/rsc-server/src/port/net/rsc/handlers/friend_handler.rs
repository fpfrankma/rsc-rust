// Translated from com.openrsc.server.net.rsc.handlers.FriendHandler by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub FriendHandler(FriendHandlerFields): Obj, "com.openrsc.server.net.rsc.handlers.FriendHandler" [PayloadProcessor] {
        max_friends: i32,
        members_max_friends: i32,
    }
    methods {
        PAYLOAD_PROCESSOR_PROCESS_ABSTRACTSTRUCT_PLAYER: fn(&Obj, &AbstractStruct, &Player) = |this, payload, player| FriendHandler::of(this).process_abstractstruct_player(&payload.cast(), player);
    }
}

impl FriendHandler {
    pub fn actual_friend_list_limit(&self, player: &Player) -> i32 {
        let client_limit: i32 = player.get_client_limitations().f().max_friends.get();
        let free_or_members_limit: i32 = if player.get_config().f().member_world.get() { 200 } else { 100 };
        return i32::min(client_limit, free_or_members_limit);
    }
    pub fn process_abstractstruct_player(&self, payload: &FriendStruct, player: &Player) {
        let friend_name: Str = payload.f().player.get();
        let friend_hash: i64 = DataConversions::username_to_hash(&friend_name);
        let max_friends: i32 = self.actual_friend_list_limit(player);
        let max_ignore: i32 = player.get_client_limitations().f().max_ignore.get();
        let friend_is_global: bool = friend_name.equals_ignore_case(&s("Global$")) || friend_name.equals_ignore_case(&s("Global"));
        let affected_player: Player = player.get_world().get_player_long(friend_hash);
        match payload.get_opcode().cast::<OpcodeIn>().checked() {
            OpcodeIn::SOCIAL_ADD_FRIEND => {
                if friend_name.equals_ignore_case(&s("")) {
                    return;
                }
                if player.get_social().friend_count() >= max_friends {
                    player.message(&s("Friend list is full"));
                    ActionSender::send_friend_list(player);
                    return;
                }
                if friend_is_global {
                    if player.get_total_level() < 0 && !player.is_player_mod() {
                        player.message(&cat!("You need at least ", 0, " total level to read Global chat. Your total level is ", player.get_total_level(), "."));
                    } else {
                        player.get_social().add_global_friend(player, false);
                    }
                    return;
                }
                let mut friend_proper_username: PlayerFriend = null();
                if friend_hash > 0_i64 {
                    let result2: Result<Flow<()>, Throwable> = attempt(|| {
                        friend_proper_username = player.get_world().get_server().get_database().get_proper_username_capitalization(&friend_name);
                        if friend_proper_username.is_null() {
                            player.message(&s("Unable to add friend - unknown player."));
                            ActionSender::send_friend_list(player);
                            return Flow::Return(());
                        }
                        Flow::Next
                    });
                    match result2 {
                        Ok(Flow::Next) => {}
                        Ok(Flow::Return(value)) => {
                            return;
                        }
                        Ok(_) => unreachable!(),
                        Err(thrown) => {
                            {
                                let e = thrown;
                            }
                        }
                    }
                }
                if friend_proper_username.is_null() {
                    return;
                }
                player.get_social().add_friend(friend_hash, 0, &friend_proper_username.f().player_name.get(), &friend_proper_username.f().former_name.get());
                ActionSender::send_friend_update(player, friend_hash, &friend_proper_username.f().player_name.get(), &friend_proper_username.f().former_name.get());
                if !affected_player.is_null() && affected_player.logged_in() {
                    let block_all: bool = (affected_player.get_settings().get_privacy_setting(PlayerSettings::PRIVACY_BLOCK_PRIVATE_MESSAGES, false) as i32) == PlayerSettingsBlockingMode::All.id();
                    let block_none: bool = (affected_player.get_settings().get_privacy_setting(PlayerSettings::PRIVACY_BLOCK_PRIVATE_MESSAGES, false) as i32) == PlayerSettingsBlockingMode::None.id();
                    if !block_all && affected_player.get_social().is_friends_with(player.get_username_hash()) {
                        ActionSender::send_friend_update(&affected_player, player.get_username_hash(), &player.get_username(), &player.get_former_name());
                        ActionSender::send_friend_update(player, friend_hash, &friend_proper_username.f().player_name.get(), &friend_proper_username.f().former_name.get());
                    } else if block_none && !affected_player.get_social().is_friends_with(player.get_username_hash()) {
                        ActionSender::send_friend_update(player, friend_hash, &friend_proper_username.f().player_name.get(), &friend_proper_username.f().former_name.get());
                    }
                }
            }
            OpcodeIn::SOCIAL_REMOVE_FRIEND => {
                if friend_is_global {
                    player.get_social().remove_global_friend(player);
                    return;
                }
                player.get_social().remove_friend(friend_hash);
                if !affected_player.is_null() && affected_player.logged_in() {
                    let block_all: bool = (player.get_settings().get_privacy_setting(PlayerSettings::PRIVACY_BLOCK_PRIVATE_MESSAGES, false) as i32) == PlayerSettingsBlockingMode::All.id();
                    if !block_all && affected_player.get_social().is_friends_with(player.get_username_hash()) {
                        let ex_friend_proper_username: Str = affected_player.get_social().get_friend_list_names().get(&Some(player.get_username_hash()));
                        let ex_friend_former_username: Str = affected_player.get_social().get_friend_list_former_names().get(&Some(player.get_username_hash()));
                        ActionSender::send_friend_update(&affected_player, player.get_username_hash(), &ex_friend_proper_username, &ex_friend_former_username);
                    }
                }
            }
            OpcodeIn::SOCIAL_ADD_IGNORE => {
                if friend_name.equals_ignore_case(&s("")) {
                    return;
                }
                if player.get_social().ignore_count() >= max_ignore {
                    player.message(&s("Ignore list full"));
                    ActionSender::send_ignore_list(player);
                    return;
                }
                let mut enemy_proper_username: PlayerFriend = null();
                if friend_hash > 0_i64 {
                    let result3: Result<Flow<()>, Throwable> = attempt(|| {
                        enemy_proper_username = player.get_world().get_server().get_database().get_proper_username_capitalization(&friend_name);
                        if enemy_proper_username.is_null() {
                            player.message(&s("Unable to add name - unknown player."));
                            ActionSender::send_ignore_list(player);
                            return Flow::Return(());
                        }
                        let staff_group: i32 = enemy_proper_username.f().group_id.get();
                        if staff_group >= 0 && staff_group <= 3 {
                            player.message(&s("Staff may not be added to ignore list"));
                            ActionSender::send_ignore_list(player);
                            return Flow::Return(());
                        }
                        Flow::Next
                    });
                    match result3 {
                        Ok(Flow::Next) => {}
                        Ok(Flow::Return(value)) => {
                            return;
                        }
                        Ok(_) => unreachable!(),
                        Err(thrown) => {
                            {
                                let e = thrown;
                            }
                        }
                    }
                }
                if enemy_proper_username.is_null() {
                    return;
                }
                player.get_social().add_ignore_2(friend_hash, DataConversions::username_to_hash(&enemy_proper_username.f().former_name.get()));
                ActionSender::send_ignore_list(player);
            }
            OpcodeIn::SOCIAL_REMOVE_IGNORE => {
                player.get_social().remove_ignore(friend_hash);
            }
            OpcodeIn::SOCIAL_SEND_PRIVATE_MESSAGE => {
                if player.get_location().on_tutorial_island() && !player.is_mod() {
                    player.message(&s("@cya@Once you finish the tutorial, this lets you send messages to your friends"));
                    return;
                }
                let friend_player: Player = player.get_world().get_player_long(friend_hash);
                if player.is_muted() && (friend_player.is_null() || !friend_player.has_elevated_priveledges()) {
                    if !player.is_shadow_muted() {
                        player.message(&cat!("You have been ", if player.get_mute_expires() == -1 { s("permanently") } else { s("temporarily") }, " muted."));
                        if player.get_mute_expires() != -1 {
                            player.message(&cat!("This mute will expire in ", player.get_minutes_mute_left(), " minutes."));
                            player.message(&s("To prevent further mutes please read the rules"));
                        }
                    }
                    return;
                }
                let mut message: Str = payload.f().message.get();
                let global_message: bool = friend_name.to_lower_case().starts_with(&s("global$")) || friend_name.equals_ignore_case(&s("global"));
                message = MessageFilter::filter(player, &message, &(if global_message { s("global chat") } else { cat!(friend_name, "'s private messages") }));
                if !player.f().speak_tongues.get() {
                    message = DataConversions::upper_case_all_first(&DataConversions::strip_bad_characters(&message));
                } else {
                    message = DataConversions::speak_tongues(&message);
                }
                if global_message {
                    if player.is_elligible_to_global_chat() {
                        player.get_world().add_global_message(&GlobalMessage::new(player, &message));
                        player.get_world().add_entry_to_snapshots(&Chatlog::new(&player.get_username(), &cat!("(Global) ", message)));
                    }
                } else {
                    if !player.is_baby_mode_filtered() {
                        player.add_private_message(&PrivateMessage::new(player, &message, friend_hash));
                        player.get_world().add_entry_to_snapshots(&Chatlog::new(&player.get_username(), &cat!("(Private) ", message)));
                    } else {
                        player.message(&s("Sorry, but someone we banned for breaking our rules is actively throwing a tantrum right now."));
                        player.message(&cat!("New accounts are not allowed to speak until they've reached ", 0, " total level during this time."));
                    }
                }
            }
            OpcodeIn::SOCIAL_ADD_DELAYED_IGNORE => {
                if player.get_social().ignore_count() >= max_ignore {
                    player.message(&s("Ignore list full"));
                    return;
                }
                player.get_social().add_ignore_2(friend_hash, 0);
                ActionSender::send_ignore_list(player);
                player.get_world().get_server().get_game_event_handler().add(&FriendHandlerDelayedEvent1::new(self, player, friend_hash, &player.get_world(), &null(), 150000, &s("Delayed ignore")));
            }
            _ => {}
        }
    }
}

class! {
    pub FriendHandlerDelayedEvent1(FriendHandlerDelayedEvent1Fields): DelayedEvent, "com.openrsc.server.net.rsc.handlers.FriendHandler$1" [] {
        outer: FriendHandler,
        c_player: Player,
        c_friend_hash: i64,
    }
    methods {
        GAME_TICK_EVENT_RUN: fn(&Obj) = |this| FriendHandlerDelayedEvent1::of(this).run();
    }
}

impl FriendHandlerDelayedEvent1 {
    pub fn new(outer: &FriendHandler, c_player: &Player, c_friend_hash: i64, world: &World, owner: &Player, delay_ms: i64, descriptor: &Str) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.f().c_player.set(c_player.clone());
        this.f().c_friend_hash.set(c_friend_hash);
        this.init(world, owner, delay_ms, descriptor);
        this
    }
    pub fn init(&self, world: &World, owner: &Player, delay_ms: i64, descriptor: &Str) {
        DelayedEvent::init(self, world, owner, delay_ms, descriptor);
    }
    pub fn run(&self) {
        self.f().c_player.get().get_social().remove_ignore(self.f().c_friend_hash.get());
        ActionSender::send_ignore_list(&self.f().c_player.get());
    }
}
