// Translated from com.openrsc.server.net.rsc.handlers.Heartbeat by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Heartbeat(HeartbeatFields): Obj, "com.openrsc.server.net.rsc.handlers.Heartbeat" [PayloadProcessor] {
    }
    methods {
        PAYLOAD_PROCESSOR_PROCESS_ABSTRACTSTRUCT_PLAYER: fn(&Obj, &AbstractStruct, &Player) = |this, payload, player| Heartbeat::of(this).process_abstractstruct_player(&payload.cast(), player);
    }
}

impl Heartbeat {
    pub fn process_abstractstruct_player(&self, payload: &IncomingNoPayloadStruct, player: &Player) {
    }
}
