// Translated from com.openrsc.server.login.LoginExecutorProcess by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub LoginExecutorProcess(LoginExecutorProcessFields): Obj, "com.openrsc.server.login.LoginExecutorProcess" [] {
        processed: bool,
    }
    methods {
    }
}

impl LoginExecutorProcess {
    pub fn init(&self) {
        self.f().processed.set(false);
    }
    pub fn process(&self) {
        self.process_internal();
        self.f().processed.set(true);
    }
    pub fn is_processed(&self) -> bool {
        return self.f().processed.get();
    }
    pub fn process_internal(&self) {
        match self.find::<fn(&Obj)>(LOGIN_EXECUTOR_PROCESS_PROCESS_INTERNAL) {
            Some(found) => found(self.obj_ref()),
            None => missing("login.LoginExecutorProcess.processInternal()"),
        }
    }
}
