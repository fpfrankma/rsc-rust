// Translated from com.openrsc.server.database.struct.PlayerRecoveryQuestions by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub PlayerRecoveryQuestions(PlayerRecoveryQuestionsFields): Obj, "com.openrsc.server.database.struct.PlayerRecoveryQuestions" [] {
        username: Str,
        question1: Str,
        question2: Str,
        question3: Str,
        question4: Str,
        question5: Str,
        answers: Array<Str>,
        date_set: i64,
        ip_set: Str,
    }
    methods {
    }
}

impl PlayerRecoveryQuestions {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        self.f().answers.set(Array::<Str>::new(5));
    }
}
