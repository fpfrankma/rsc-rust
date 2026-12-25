// Translated from com.openrsc.server.login.BankPinChangeRequest by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub BankPinChangeRequest(BankPinChangeRequestFields): LoginExecutorProcess, "com.openrsc.server.login.BankPinChangeRequest" [] {
        server: Server,
        player: Player,
        new_bank_pin: Str,
        old_bank_pin: Str,
    }
    methods {
        LOGIN_EXECUTOR_PROCESS_PROCESS_INTERNAL: fn(&Obj) = |this| BankPinChangeRequest::of(this).process_internal();
    }
}

impl BankPinChangeRequest {
    pub fn new(server: &Server, player: &Player, old_bank_pin: &Str, new_bank_pin: &Str) -> Self {
        let this = Self::create();
        this.init(server, player, old_bank_pin, new_bank_pin);
        this
    }
    pub fn init(&self, server: &Server, player: &Player, old_bank_pin: &Str, new_bank_pin: &Str) {
        LoginExecutorProcess::init(self);
        self.f().server.set(server.clone());
        self.f().player.set(player.clone());
        self.f().new_bank_pin.set(new_bank_pin.clone());
        self.f().old_bank_pin.set(old_bank_pin.clone());
    }
    pub fn get_ip_address(&self) -> Str {
        return self.get_player().get_current_ip();
    }
    pub fn get_player(&self) -> Player {
        return self.f().player.get();
    }
    pub fn get_old_bank_pin(&self) -> Str {
        return self.f().old_bank_pin.get();
    }
    pub fn get_new_bank_pin(&self) -> Str {
        return self.f().new_bank_pin.get();
    }
    pub fn get_server(&self) -> Server {
        return self.f().server.get();
    }
    pub fn process_internal(&self) {
        let result1: Result<Flow<()>, Throwable> = attempt(|| {
            if !self.get_server().get_packet_filter().should_allow_login(&self.get_ip_address(), false) {
                self.get_player().player_server_message(MessageType::QUEST, &s("Bank pin not able to be reset due to previous requests. Please try again."));
                return Flow::Return(());
            }
            if self.get_new_bank_pin().is_null() && self.get_old_bank_pin().is_null() {
                self.get_player().set_suspicious_player(true, &s("no new or old bank pin set when attempting to change bank pin"));
                return Flow::Return(());
            }
            if self.get_player().get_cache().has_key(&s("bank_pin")) && self.get_old_bank_pin().is_null() {
                self.get_player().player_server_message(MessageType::QUEST, &s("You already have a bank pin"));
                return Flow::Return(());
            }
            if !self.get_player().get_cache().has_key(&s("bank_pin")) && self.get_new_bank_pin().is_null() {
                self.get_player().player_server_message(MessageType::QUEST, &s("You do not have a bank pin to remove"));
                return Flow::Return(());
            }
            if !self.get_player().get_cache().has_key(&s("bank_pin")) && !self.get_new_bank_pin().is_null() && !self.get_old_bank_pin().is_null() {
                self.get_player().player_server_message(MessageType::QUEST, &s("You do not have a bank pin to change"));
                return Flow::Return(());
            }
            if self.get_old_bank_pin().same(&s("cancel")) {
                self.get_player().player_server_message(MessageType::QUEST, &s("Can not change bank pin: No old bank pin entered"));
                return Flow::Return(());
            }
            if self.get_new_bank_pin().same(&s("cancel")) {
                self.get_player().player_server_message(MessageType::QUEST, &s("You have not entered a new bank pin. No bank pin set"));
                return Flow::Return(());
            }
            let mut hashed_bank_pin: Str = null();
            let player_login_data: PlayerLoginData = self.get_player().get_world().get_server().get_database().get_player_login_data(&self.get_player().get_username());
            let salt: Str = player_login_data.f().salt.get();
            if !self.get_old_bank_pin().is_null() && self.get_player().get_cache().has_key(&s("bank_pin")) {
                if !DataConversions::check_password(&self.get_old_bank_pin(), &salt, &self.get_player().get_cache().get_string(&s("bank_pin"))) {
                    self.get_player().player_server_message(MessageType::QUEST, &s("Can not change bank pin: Invalid old bank pin"));
                    return Flow::Return(());
                }
            }
            if !self.get_new_bank_pin().is_null() {
                hashed_bank_pin = DataConversions::hash_password(&self.get_new_bank_pin(), &salt);
                self.get_player().player_server_message(MessageType::QUEST, &(if self.get_old_bank_pin().is_null() { s("Bank pin set") } else { s("Bank pin changed") }));
                self.get_player().get_cache().store_string_string(&s("bank_pin"), &hashed_bank_pin);
            } else {
                self.get_player().player_server_message(MessageType::QUEST, &s("Your bank pin has been removed"));
                self.get_player().get_cache().remove(&s("bank_pin"));
            }
            self.get_player().set_attribute(&s("bankpin"), &Object::from(true));
            Flow::Next
        });
        match result1 {
            Ok(Flow::Next) => {}
            Ok(Flow::Return(value)) => {
                return;
            }
            Ok(_) => unreachable!(),
            Err(thrown) => {
                {
                    let e = thrown;
                    self.get_player().player_server_message(MessageType::QUEST, &s("There was an error while attempting to change your bank pin"));
                }
            }
        }
    }
}
