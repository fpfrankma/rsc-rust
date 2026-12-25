// Translated from com.openrsc.server.database.struct.InvoluntaryChangeDetails by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub InvoluntaryChangeDetails(InvoluntaryChangeDetailsFields): Obj, "com.openrsc.server.database.struct.InvoluntaryChangeDetails" [] {
        username: Str,
        change_type: UsernameChangeType,
    }
    methods {
    }
}

impl InvoluntaryChangeDetails {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
}
