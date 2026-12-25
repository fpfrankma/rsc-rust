// Translated from com.openrsc.server.database.struct.PlayerContactDetails by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub PlayerContactDetails(PlayerContactDetailsFields): Obj, "com.openrsc.server.database.struct.PlayerContactDetails" [] {
        username: Str,
        full_name: Str,
        zip_code: Str,
        country: Str,
        email: Str,
        date_modified: i64,
        ip: Str,
    }
    methods {
    }
}

impl PlayerContactDetails {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
}
