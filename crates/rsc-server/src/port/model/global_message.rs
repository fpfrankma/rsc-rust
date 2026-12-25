// Translated from com.openrsc.server.model.GlobalMessage by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub GlobalMessage(GlobalMessageFields): Obj, "com.openrsc.server.model.GlobalMessage" [] {
        player: Player,
        message: Str,
    }
    methods {
    }
}

impl GlobalMessage {
    pub fn new(player: &Player, message: &Str) -> Self {
        let this = Self::create();
        this.init(player, message);
        this
    }
    pub fn init(&self, player: &Player, message: &Str) {
        self.set_player(player);
        self.set_message(message);
    }
    pub fn get_player(&self) -> Player {
        return self.f().player.get();
    }
    pub fn set_player(&self, player: &Player) {
        self.f().player.set(player.clone());
    }
    pub fn get_message(&self) -> Str {
        return self.f().message.get();
    }
    pub fn set_message(&self, message: &Str) {
        self.f().message.set(message.clone());
    }
}
