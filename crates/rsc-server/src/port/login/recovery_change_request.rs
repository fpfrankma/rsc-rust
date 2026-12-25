// Translated from com.openrsc.server.login.RecoveryChangeRequest by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub RecoveryChangeRequest(RecoveryChangeRequestFields): LoginExecutorProcess, "com.openrsc.server.login.RecoveryChangeRequest" [] {
        server: Server,
        channel: Channel,
        player: Player,
        questions: Array<Str>,
        answers: Array<Str>,
    }
    methods {
        LOGIN_EXECUTOR_PROCESS_PROCESS_INTERNAL: fn(&Obj) = |this| RecoveryChangeRequest::of(this).process_internal();
    }
}

impl RecoveryChangeRequest {
    pub fn new(server: &Server, channel: &Channel, player: &Player, questions: &Array<Str>, answers: &Array<Str>) -> Self {
        let this = Self::create();
        this.init(server, channel, player, questions, answers);
        this
    }
    pub fn init(&self, server: &Server, channel: &Channel, player: &Player, questions: &Array<Str>, answers: &Array<Str>) {
        LoginExecutorProcess::init(self);
        self.f().server.set(server.clone());
        self.f().channel.set(channel.clone());
        self.set_player(player);
        self.set_answers(answers);
        self.set_questions(questions);
    }
    pub fn get_player(&self) -> Player {
        return self.f().player.get();
    }
    pub fn set_player(&self, player: &Player) {
        self.f().player.set(player.clone());
    }
    pub fn get_questions(&self) -> Array<Str> {
        return self.f().questions.get();
    }
    pub fn set_questions(&self, questions: &Array<Str>) {
        self.f().questions.set(questions.clone());
    }
    pub fn get_answers(&self) -> Array<Str> {
        return self.f().answers.get();
    }
    pub fn set_answers(&self, answers: &Array<Str>) {
        self.f().answers.set(answers.clone());
    }
    pub fn process_internal(&self) {
        let result1: Result<Flow<()>, Throwable> = attempt(|| {
            let mut contains_all_info: bool = true;
            {
                let mut i: i32 = 0;
                while i < self.get_questions().len() {
                    if self.get_questions().at(i).is_null() || self.get_questions().at(i).trim().is_empty() {
                        contains_all_info = false;
                    }
                    i += 1;
                }
            }
            {
                let mut i: i32 = 0;
                while i < self.get_answers().len() {
                    if self.get_answers().at(i).is_null() || self.get_answers().at(i).trim().is_empty() {
                        contains_all_info = false;
                    }
                    i += 1;
                }
            }
            let player_id: i32 = self.get_player().get_database_id();
            if player_id == -1 {
                return Flow::Return(());
            }
            let recovery_questions: PlayerRecoveryQuestions = self.get_player().get_world().get_server().get_database().get_player_recovery_data(player_id);
            let mut recovery_set: bool = false;
            if recovery_questions.is_null() {
                recovery_set = false;
            } else {
                let recovery_change_questions: PlayerRecoveryQuestions = self.get_player().get_world().get_server().get_database().get_player_change_recovery_data(player_id);
                if recovery_change_questions.is_null() || DataConversions::get_days_since_time(Some(recovery_change_questions.f().date_set.get())) >= 14 {
                    recovery_set = true;
                } else {
                    ActionSender::send_message(&self.get_player(), &s("You have pending recovery questions to get applied"));
                    return Flow::Return(());
                }
            }
            if !contains_all_info {
                ActionSender::send_message(&self.get_player(), &s("Could not set recovery questions, one or more fields empty"));
                return Flow::Return(());
            }
            let salt: Str = self.get_player().get_world().get_server().get_database().get_player_login_data(&self.get_player().get_username()).f().salt.get();
            for i in 0..5 {
                self.get_questions().set(i, DataConversions::max_len_string(&self.get_questions().at(i), 50, true));
                self.get_answers().set(i, DataConversions::hash_password(&self.get_answers().at(i), &salt));
            }
            let new_recovery: PlayerRecoveryQuestions = PlayerRecoveryQuestions::new();
            new_recovery.f().username.set(self.get_player().get_username());
            new_recovery.f().question1.set(self.get_questions().at(0));
            new_recovery.f().question2.set(self.get_questions().at(1));
            new_recovery.f().question3.set(self.get_questions().at(2));
            new_recovery.f().question4.set(self.get_questions().at(3));
            new_recovery.f().question5.set(self.get_questions().at(4));
            {
                let mut i: i32 = 0;
                while i < self.get_answers().len() {
                    new_recovery.f().answers.get().set(i, self.get_answers().at(i));
                    i += 1;
                }
            }
            new_recovery.f().date_set.set(System::current_time_millis() / 1000);
            new_recovery.f().ip_set.set(self.get_player().get_current_ip());
            if recovery_set {
                self.get_player().get_world().get_server().get_database().new_player_change_recovery_data(player_id, &new_recovery);
            } else {
                self.get_player().get_world().get_server().get_database().new_player_recovery_data(player_id, &new_recovery);
            }
            if !recovery_set {
                ActionSender::send_message(&self.get_player(), &s("Recovery questions set successfully!"));
            } else {
                ActionSender::send_message(&self.get_player(), &s("Your request to change recovery has been submitted"));
            }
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
