// Translated from com.openrsc.server.model.TelePoint by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub TelePoint(TelePointFields): Point, "com.openrsc.server.model.TelePoint" [] {
        command: Str,
    }
    methods {
    }
}

impl TelePoint {
    pub fn get_command(&self) -> Str {
        return self.f().command.get();
    }
}
