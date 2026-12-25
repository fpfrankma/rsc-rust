// Translated from com.openrsc.server.login.BankPinVerifyRequest by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub BankPinVerifyRequest(BankPinVerifyRequestFields): LoginExecutorProcess, "com.openrsc.server.login.BankPinVerifyRequest" [] {
        server: Server,
        player: Player,
        bank_pin: Str,
    }
    methods {
        LOGIN_EXECUTOR_PROCESS_PROCESS_INTERNAL: fn(&Obj) = |this| BankPinVerifyRequest::of(this).process_internal();
    }
}

impl BankPinVerifyRequest {
    pub fn new(server: &Server, player: &Player, bank_pin: &Str) -> Self {
        let this = Self::create();
        this.init(server, player, bank_pin);
        this
    }
    pub fn init(&self, server: &Server, player: &Player, bank_pin: &Str) {
        LoginExecutorProcess::init(self);
        self.f().server.set(server.clone());
        self.f().player.set(player.clone());
        self.f().bank_pin.set(bank_pin.clone());
    }
    pub fn get_ip_address(&self) -> Str {
        return self.get_player().get_current_ip();
    }
    pub fn get_player(&self) -> Player {
        return self.f().player.get();
    }
    pub fn get_bank_pin(&self) -> Str {
        return self.f().bank_pin.get();
    }
    pub fn get_server(&self) -> Server {
        return self.f().server.get();
    }
    pub fn process_internal(&self) {
        let result1: Result<Flow<()>, Throwable> = attempt(|| {
            if !self.get_server().get_packet_filter().should_allow_login(&self.get_ip_address(), false) {
                self.get_player().message(&s("Bank pin not able to be verified due to previous requests. Please try again."));
                return Flow::Return(());
            }
            if self.get_player().get_attribute_2(&s("bankpin"), &Some(false)).unwrap() {
                return Flow::Return(());
            }
            let mut salt: Str = null();
            let player_login_data: PlayerLoginData = self.get_player().get_world().get_server().get_database().get_player_login_data(&self.get_player().get_username());
            salt = player_login_data.f().salt.get();
            if self.get_player().get_cache().has_key(&s("bank_pin")) {
                if !DataConversions::check_password(&self.get_bank_pin(), &salt, &self.get_player().get_cache().get_string(&s("bank_pin"))) {
                    self.get_player().message(&s("Bank pin incorrect"));
                    return Flow::Return(());
                }
            } else {
                self.get_player().set_attribute(&s("bankpin"), &Object::from(true));
                return Flow::Return(());
            }
            self.get_player().message(&s("You have correctly entered your bank pin"));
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
                    self.get_player().message(&s("There was an error while attempting to verify your bank pin."));
                }
            }
        }
    }
}
