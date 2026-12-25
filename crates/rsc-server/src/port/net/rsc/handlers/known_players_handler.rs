// Translated from com.openrsc.server.net.rsc.handlers.KnownPlayersHandler by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub KnownPlayersHandler(KnownPlayersHandlerFields): Obj, "com.openrsc.server.net.rsc.handlers.KnownPlayersHandler" [PayloadProcessor] {
    }
    methods {
        PAYLOAD_PROCESSOR_PROCESS_ABSTRACTSTRUCT_PLAYER: fn(&Obj, &AbstractStruct, &Player) = |this, payload, player| KnownPlayersHandler::of(this).process_abstractstruct_player(&payload.cast(), player);
    }
}

impl KnownPlayersHandler {
    pub fn process_abstractstruct_player(&self, payload: &KnownPlayersStruct, player: &Player) {
        player.f().known_players_count.set(payload.f().player_count.get());
        {
            let mut i: i32 = 0;
            while i < payload.f().player_count.get() {
                player.f().known_player_pids.get().set(i, payload.f().player_server_appearance_id.get().at(i));
                player.f().known_player_appearance_ids.get().set(i, payload.f().player_server_appearance_id.get().at(i));
                i += 1;
            }
        }
    }
}
