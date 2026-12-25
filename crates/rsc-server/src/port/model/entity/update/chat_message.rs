// Translated from com.openrsc.server.model.entity.update.ChatMessage by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub ChatMessage(ChatMessageFields): Obj, "com.openrsc.server.model.entity.update.ChatMessage" [] {
        message: Array<i8>,
        recipient: Mob,
        sender: Mob,
        message_string: Str,
        muted: bool,
    }
    methods {
    }
}

impl ChatMessage {
    pub fn new_mob_string_mob(sender: &Mob, message: &Str, recipient: &Mob) -> Self {
        let this = Self::create();
        this.init_mob_string_mob(sender, message, recipient);
        this
    }
    pub fn init_mob_string_mob(&self, sender: &Mob, message: &Str, recipient: &Mob) {
        self.f().recipient.set(null());
        self.f().sender.set(sender.clone());
        self.set_message_string(message);
        self.set_message(&message.get_bytes());
        self.f().recipient.set(recipient.clone());
        self.f().muted.set(false);
    }
    pub fn new(sender2: &Player, read_string: &Str) -> Self {
        let this = Self::create();
        this.init(sender2, read_string);
        this
    }
    pub fn init(&self, sender2: &Player, read_string: &Str) {
        self.f().recipient.set(null());
        self.f().sender.set(sender2.up());
        self.set_message_string(read_string);
        self.set_message(&read_string.get_bytes());
        self.f().muted.set(false);
    }
    pub fn new_player_string_boolean(sender2: &Player, read_string: &Str, muted: bool) -> Self {
        let this = Self::create();
        this.init_player_string_boolean(sender2, read_string, muted);
        this
    }
    pub fn init_player_string_boolean(&self, sender2: &Player, read_string: &Str, muted: bool) {
        self.f().recipient.set(null());
        self.f().sender.set(sender2.up());
        self.set_message_string(read_string);
        self.set_message(&read_string.get_bytes());
        self.f().muted.set(muted);
    }
    pub fn set_message(&self, message: &Array<i8>) {
        self.f().message.set(message.clone());
    }
    pub fn get_recipient(&self) -> Mob {
        return self.f().recipient.get();
    }
    pub fn get_sender(&self) -> Mob {
        return self.f().sender.get();
    }
    pub fn get_message_string(&self) -> Str {
        return self.f().message_string.get();
    }
    pub fn get_muted(&self) -> bool {
        return self.f().muted.get();
    }
    pub fn set_message_string(&self, message_string: &Str) {
        self.f().message_string.set(message_string.clone());
    }
}
