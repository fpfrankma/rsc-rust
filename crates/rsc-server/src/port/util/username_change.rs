// Translated from com.openrsc.server.util.UsernameChange by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub UsernameChange(UsernameChangeFields): Obj, "com.openrsc.server.util.UsernameChange" [] {
        command_user: Player,
        server: Server,
        target_player_database_id: i32,
        former_former_name: Str,
        former_name: Str,
        new_username: Str,
        change_type: UsernameChangeType,
        reason: Str,
    }
    methods {
    }
}

impl UsernameChange {
    pub fn do_change_username(&self) {
        let command_user_username: Str = if self.f().command_user.get().is_null() { s("(login/self)") } else { self.f().command_user.get().get_username() };
        let former_username_hash: i64 = DataConversions::username_to_hash(&self.f().former_name.get());
        let should_be_offline: Player = self.f().server.get().get_world().get_player_long(former_username_hash);
        if !should_be_offline.is_null() && !should_be_offline.is_unregistering() {
            return;
        }
        let former_name_hash: i64 = DataConversions::username_to_hash(&self.f().former_name.get());
        let new_username_hash: i64 = DataConversions::username_to_hash(&self.f().new_username.get());
        for player in self.f().server.get().get_world().get_players().each() {
            if player.get_social().get_friend_list().get_or_default(&Some(former_name_hash), &Some(-1)).unwrap() != -1 {
                player.get_social().remove_friend(former_name_hash);
                let mut former_name_friend_list: Str = self.f().former_name.get();
                if self.f().change_type.get() == UsernameChangeType::RELEASED {
                    former_name_friend_list = cat!("$", self.f().former_name.get());
                }
                player.get_social().add_friend(new_username_hash, 0, &self.f().new_username.get(), &former_name_friend_list);
                ActionSender::update_friend_list_because_name_change(&player, &self.f().former_name.get(), &self.f().new_username.get());
            }
            if player.get_social().get_ignore_list().index_of(&Some(former_name_hash)) != -1 {
                player.get_social().remove_ignore(former_name_hash);
                player.get_social().add_ignore_2(new_username_hash, former_name_hash);
                ActionSender::send_update_ignore_because_of_name_change(&player, &DataConversions::hash_to_username(new_username_hash), &DataConversions::hash_to_username(former_name_hash), true);
            }
        }
        self.f().server.get().get_database().rename_player(self.f().target_player_database_id.get(), &self.f().former_former_name.get(), &self.f().former_name.get(), &self.f().new_username.get(), self.f().change_type.get().id());
        self.f().server.get().get_database().insert_former_name(self.f().target_player_database_id.get(), &self.f().former_name.get(), &command_user_username, self.f().change_type.get().id(), &self.f().reason.get());
        if !self.f().command_user.get().is_null() {
            self.f().command_user.get().message(&cat!("@red@", self.f().former_name.get(), "@whi@ was successfully renamed to @cya@", self.f().new_username.get()));
        }
    }
}
