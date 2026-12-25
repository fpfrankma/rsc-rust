// Translated from com.openrsc.server.login.ValidatedLogin by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub ValidatedLogin(ValidatedLoginFields): Obj, "com.openrsc.server.login.ValidatedLogin" [] {
        response_code: i32,
    }
    methods {
    }
}

impl ValidatedLogin {
    pub fn new(response_code: i32) -> Self {
        let this = Self::create();
        this.init(response_code);
        this
    }
    pub fn init(&self, response_code: i32) {
        self.f().response_code.set(response_code);
    }
}
