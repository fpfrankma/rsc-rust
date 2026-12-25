// Translated from com.openrsc.server.model.entity.player.Social by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Social(SocialFields): Obj, "com.openrsc.server.model.entity.player.Social" [] {
        player: Player,
        friend_list: Map<Option<i64>, Option<i32>>,
        friend_list_names: Map<Option<i64>, Str>,
        friend_list_former_names: Map<Option<i64>, Str>,
        ignore_list: List<Option<i64>>,
        ignore_list_former_names: Map<Option<i64>, Option<i64>>,
    }
    methods {
    }
}

impl Social {
    pub fn new(player: &Player) -> Self {
        let this = Self::create();
        this.init(player);
        this
    }
    pub fn init(&self, player: &Player) {
        self.f().friend_list.set(Map::<Option<i64>, Option<i32>>::sorted());
        self.f().friend_list_names.set(Map::<Option<i64>, Str>::sorted());
        self.f().friend_list_former_names.set(Map::<Option<i64>, Str>::sorted());
        self.f().ignore_list.set(List::<Option<i64>>::new());
        self.f().ignore_list_former_names.set(Map::<Option<i64>, Option<i64>>::sorted());
        self.f().player.set(player.clone());
    }
    pub fn add_friend(&self, id: i64, world: i32, friend_name: &Str, friend_former_name: &Str) {
        self.f().friend_list.get().put(&Some(id), &Some(world));
        self.f().friend_list_names.get().put(&Some(id), friend_name);
        self.f().friend_list_former_names.get().put(&Some(id), friend_former_name);
    }
    pub fn add_ignore_2(&self, id: i64, former_id: i64) {
        self.f().ignore_list.get().add(&Some(id));
        self.f().ignore_list_former_names.get().put(&Some(id), &Some(former_id));
    }
    pub fn remove_friend(&self, id: i64) {
        self.f().friend_list.get().remove(&Some(id));
        self.f().friend_list_names.get().remove(&Some(id));
        self.f().friend_list_former_names.get().remove(&Some(id));
    }
    pub fn remove_ignore(&self, id: i64) {
        self.f().ignore_list.get().remove(&Some(id));
    }
    pub fn is_friends_with(&self, username_hash: i64) -> bool {
        return self.f().friend_list.get().contains_key(&Some(username_hash));
    }
    pub fn is_ignoring(&self, username_hash: i64) -> bool {
        return self.f().ignore_list.get().contains(&Some(username_hash));
    }
    pub fn get_friend_list(&self) -> Map<Option<i64>, Option<i32>> {
        return self.f().friend_list.get();
    }
    pub fn get_friend_list_names(&self) -> Map<Option<i64>, Str> {
        return self.f().friend_list_names.get();
    }
    pub fn get_friend_list_former_names(&self) -> Map<Option<i64>, Str> {
        return self.f().friend_list_former_names.get();
    }
    pub fn get_ignore_list(&self) -> List<Option<i64>> {
        return self.f().ignore_list.get();
    }
    pub fn get_ignore_list_former_names(&self) -> Map<Option<i64>, Option<i64>> {
        return self.f().ignore_list_former_names.get();
    }
    pub fn friend_count(&self) -> i32 {
        return if self.f().player.get().get_block_global_friend().unwrap() { self.f().friend_list.get().size() - 1 } else { self.f().friend_list.get().size() };
    }
    pub fn ignore_count(&self) -> i32 {
        return self.f().ignore_list.get().size();
    }
    pub fn add_friends(&self, friends: &Array<PlayerFriend>) {
        for l in friends.each() {
            self.f().friend_list.get().put(&Some(l.f().player_hash.get()), &Some(0));
            self.f().friend_list_names.get().put(&Some(l.f().player_hash.get()), &l.f().player_name.get());
            self.f().friend_list_former_names.get().put(&Some(l.f().player_hash.get()), &l.f().former_name.get());
        }
        self.f().friend_list.get().put(&Some(-9223372036854775808), &Some(0));
        self.f().friend_list_names.get().put(&Some(-9223372036854775808), &s("Global$"));
    }
    pub fn add_ignore(&self, ignores: &Array<PlayerIgnore>) {
        for l in ignores.each() {
            self.f().ignore_list.get().add(&Some(l.f().ignored_username_hash.get()));
            self.f().ignore_list_former_names.get().put(&Some(l.f().ignored_username_hash.get()), &Some(l.f().ignored_former_username_hash.get()));
        }
    }
    pub fn alert_of_login(&self, player: &Player) {
        let block_all: bool = (player.get_settings().get_privacy_setting(PlayerSettings::PRIVACY_BLOCK_PRIVATE_MESSAGES, false) as i32) == PlayerSettingsBlockingMode::All.id();
        let block_none: bool = (player.get_settings().get_privacy_setting(PlayerSettings::PRIVACY_BLOCK_PRIVATE_MESSAGES, false) as i32) == PlayerSettingsBlockingMode::None.id();
        if self.f().friend_list.get().contains_key(&Some(player.get_username_hash())) && (block_none || player.get_social().is_friends_with(self.f().player.get().get_username_hash()) && !block_all) {
            ActionSender::send_friend_update(&self.f().player.get(), player.get_username_hash(), &player.get_username(), &player.get_former_name());
        } else if !self.f().player.get().get_social().is_friends_with(player.get_username_hash()) && self.f().player.get().get_username_hash() != player.get_username_hash() {
        }
    }
    pub fn alert_of_logout(&self, player: &Player) {
        if self.f().friend_list.get().contains_key(&Some(player.get_username_hash())) {
            ActionSender::send_friend_update(&self.f().player.get(), player.get_username_hash(), &player.get_username(), &player.get_former_name());
        }
    }
    pub fn add_global_friend(&self, player: &Player, green: bool) {
        player.get_cache().store(&s("setting_block_global_friend"), Some(false));
        player.player_server_message(MessageType::QUEST, &cat!(if green { s("@gre@") } else { s("@whi@") }, "You are now able to read \"Global chat\"."));
        player.player_server_message(MessageType::QUEST, &cat!("@whi@When you reach a total level of ", 150, ", you will be able to send messages to global chat as well."));
        player.player_server_message(MessageType::QUEST, &s("@whi@Type @gre@::globalchat@whi@ or @gre@::gc@whi@ for more information."));
        ActionSender::send_friend_update(player, -9223372036854775808, &s("Global$"), &s(""));
    }
    pub fn remove_global_friend(&self, player: &Player) {
        player.get_cache().store(&s("setting_block_global_friend"), Some(true));
        player.player_server_message(MessageType::QUEST, &s("@whi@You will no longer see any Global chat."));
        player.player_server_message(MessageType::QUEST, &s("@whi@Add @gre@Global$@whi@ as a friend if this was a mistake."));
        ActionSender::send_friend_update(player, -9223372036854775808, &s("Global$"), &s(""));
    }
    pub fn message_player_they_just_became_eligible_for_global_chat(&self, player: &Player) {
        player.message(&s("@gre@You have now met the total level requirement to participate in Global chat!"));
    }
    pub fn message_player_off_tutorial_if_they_are_eligible_for_global_chat(&self, player: &Player) {
        if player.is_null() {
            return;
        }
        if player.get_total_level() < 0 {
            return;
        }
        player.get_social().add_global_friend(player, true);
    }
}
