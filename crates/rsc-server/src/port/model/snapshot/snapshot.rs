// Translated from com.openrsc.server.model.snapshot.Snapshot by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Snapshot(SnapshotFields): Obj, "com.openrsc.server.model.snapshot.Snapshot" [] {
        owner: Str,
        event_time: i64,
    }
    methods {
    }
}

impl Snapshot {
    pub fn init(&self, owner: &Str) {
        self.f().owner.set(owner.clone());
        self.f().event_time.set(System::current_time_millis());
    }
    pub fn get_timestamp(&self) -> i64 {
        return self.f().event_time.get();
    }
    pub fn get_owner(&self) -> Str {
        return self.f().owner.get();
    }
}
