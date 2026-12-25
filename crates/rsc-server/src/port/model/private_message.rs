// Translated from com.openrsc.server.model.PrivateMessage by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub PrivateMessage(PrivateMessageFields): Obj, "com.openrsc.server.model.PrivateMessage" [] {
        player: Player,
        message: Str,
        friend: i64,
    }
    methods {
    }
}

impl PrivateMessage {
    pub fn new(player: &Player, message: &Str, friend: i64) -> Self {
        let this = Self::create();
        this.init(player, message, friend);
        this
    }
    pub fn init(&self, player: &Player, message: &Str, friend: i64) {
        self.set_player(player);
        self.set_message(message);
        self.set_friend(friend);
    }
    pub fn set_player(&self, player: &Player) {
        self.f().player.set(player.clone());
    }
    pub fn get_friend(&self) -> i64 {
        return self.f().friend.get();
    }
    pub fn set_friend(&self, friend: i64) {
        self.f().friend.set(friend);
    }
    pub fn get_message(&self) -> Str {
        return self.f().message.get();
    }
    pub fn set_message(&self, message: &Str) {
        self.f().message.set(message.clone());
    }
}
