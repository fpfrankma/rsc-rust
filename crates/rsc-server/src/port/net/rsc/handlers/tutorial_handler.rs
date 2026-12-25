// Translated from com.openrsc.server.net.rsc.handlers.TutorialHandler by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub TutorialHandler(TutorialHandlerFields): Obj, "com.openrsc.server.net.rsc.handlers.TutorialHandler" [PayloadProcessor] {
    }
    methods {
        PAYLOAD_PROCESSOR_PROCESS_ABSTRACTSTRUCT_PLAYER: fn(&Obj, &AbstractStruct, &Player) = |this, payload, player| TutorialHandler::of(this).process_abstractstruct_player(&payload.cast(), player);
    }
}

impl TutorialHandler {
    pub fn process_abstractstruct_player(&self, payload: &IncomingNoPayloadStruct, player: &Player) {
        if player.is_null() {
            return;
        }
        player.skip_tutorial();
    }
}
