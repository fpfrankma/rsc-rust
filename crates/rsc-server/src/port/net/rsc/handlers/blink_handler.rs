// Translated from com.openrsc.server.net.rsc.handlers.BlinkHandler by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub BlinkHandler(BlinkHandlerFields): Obj, "com.openrsc.server.net.rsc.handlers.BlinkHandler" [PayloadProcessor] {
    }
    methods {
        PAYLOAD_PROCESSOR_PROCESS_ABSTRACTSTRUCT_PLAYER: fn(&Obj, &AbstractStruct, &Player) = |this, payload, player| BlinkHandler::of(this).process_abstractstruct_player(&payload.cast(), player);
    }
}

impl BlinkHandler {
    pub fn process_abstractstruct_player(&self, payload: &TargetPositionStruct, player: &Player) {
        let coord_x: i32 = payload.f().coordinate.get().get_x();
        let coord_y: i32 = payload.f().coordinate.get().get_y();
        if player.is_mod() {
            player.teleport(coord_x, coord_y);
            if !player.get_possessing().is_null() {
                player.reset_following();
            }
        } else {
            player.set_suspicious_player(true, &s("non mod player tried to blink"));
        }
    }
}
