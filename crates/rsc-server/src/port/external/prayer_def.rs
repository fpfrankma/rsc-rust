// Translated from com.openrsc.server.external.PrayerDef by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub PrayerDef(PrayerDefFields): EntityDef, "com.openrsc.server.external.PrayerDef" [] {
        drain_rate: i32,
        req_level: i32,
    }
    methods {
    }
}

impl PrayerDef {
    pub fn get_drain_rate(&self) -> i32 {
        return self.f().drain_rate.get();
    }
    pub fn get_req_level(&self) -> i32 {
        return self.f().req_level.get();
    }
}
