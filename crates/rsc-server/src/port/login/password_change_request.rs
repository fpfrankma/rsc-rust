// Translated from com.openrsc.server.login.PasswordChangeRequest by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub PasswordChangeRequest(PasswordChangeRequestFields): LoginExecutorProcess, "com.openrsc.server.login.PasswordChangeRequest" [] {
        server: Server,
        channel: Channel,
        player: Player,
        old_password: Str,
        new_password: Str,
    }
    methods {
        LOGIN_EXECUTOR_PROCESS_PROCESS_INTERNAL: fn(&Obj) = |this| PasswordChangeRequest::of(this).process_internal();
    }
}

impl PasswordChangeRequest {
    pub fn new(server: &Server, channel: &Channel, player: &Player, old_password: &Str, new_password: &Str) -> Self {
        let this = Self::create();
        this.init(server, channel, player, old_password, new_password);
        this
    }
    pub fn init(&self, server: &Server, channel: &Channel, player: &Player, old_password: &Str, new_password: &Str) {
        LoginExecutorProcess::init(self);
        self.f().server.set(server.clone());
        self.f().channel.set(channel.clone());
        self.set_player(player);
        self.set_old_password(old_password);
        self.set_new_password(new_password);
    }
    pub fn get_player(&self) -> Player {
        return self.f().player.get();
    }
    pub fn set_player(&self, player: &Player) {
        self.f().player.set(player.clone());
    }
    pub fn get_old_password(&self) -> Str {
        return self.f().old_password.get();
    }
    pub fn set_old_password(&self, old_password: &Str) {
        self.f().old_password.set(old_password.clone());
    }
    pub fn get_new_password(&self) -> Str {
        return self.f().new_password.get();
    }
    pub fn set_new_password(&self, new_password: &Str) {
        self.f().new_password.set(new_password.clone());
    }
    pub fn get_server(&self) -> Server {
        return self.f().server.get();
    }
    pub fn process_internal(&self) {
        let result1: Result<Flow<()>, Throwable> = attempt(|| {
            let player_data: PlayerLoginData = self.get_player().get_world().get_server().get_database().get_player_login_data(&self.f().player.get().get_username());
            let last_db_pass: Str = player_data.f().password.get();
            let d_bsalt: Str = player_data.f().salt.get();
            let mut new_db_pass: Str = null();
            let player_id: i32 = self.get_player().get_id();
            if !DataConversions::check_password(&self.get_old_password(), &d_bsalt, &last_db_pass) {
                ActionSender::send_message(&self.get_player(), &s("No changes made, your current password did not match"));
                return Flow::Return(());
            }
            if self.get_new_password().length() < 4 || self.get_new_password().length() > 20 {
                ActionSender::send_message(&self.get_player(), &s("No changes made, your new password must be 4-20 characters."));
                return Flow::Return(());
            }
            new_db_pass = DataConversions::hash_password(&self.get_new_password(), &d_bsalt);
            self.get_player().get_world().get_server().get_database().save_new_password(player_id, &new_db_pass);
            let mut last_pw: Str = null();
            let mut earlier_pw: Str = null();
            let result2: Result<Flow<()>, Throwable> = attempt(|| {
                earlier_pw = self.get_server().get_database().get_previous_password(player_id);
                Flow::Next
            });
            match result2 {
                Ok(Flow::Next) => {}
                Ok(_) => unreachable!(),
                Err(thrown) => {
                    {
                        let e = thrown;
                        earlier_pw = s("");
                    }
                }
            }
            last_pw = last_db_pass.clone();
            self.get_player().get_world().get_server().get_database().save_previous_passwords(player_id, &last_pw, &earlier_pw);
            ActionSender::send_message(&self.get_player(), &s("Your password was successfully changed!"));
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
                }
            }
        }
    }
}
