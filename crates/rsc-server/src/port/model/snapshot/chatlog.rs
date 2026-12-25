// Translated from com.openrsc.server.model.snapshot.Chatlog by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Chatlog(ChatlogFields): Snapshot, "com.openrsc.server.model.snapshot.Chatlog" [] {
        message: Str,
    }
    methods {
    }
}

impl Chatlog {
    pub fn new(sender: &Str, chatstring: &Str) -> Self {
        let this = Self::create();
        this.init(sender, chatstring);
        this
    }
    pub fn init(&self, sender: &Str, chatstring: &Str) {
        Snapshot::init(self, sender);
        self.set_message(chatstring);
    }
    pub fn set_message(&self, message: &Str) {
        self.f().message.set(message.clone());
    }
}
