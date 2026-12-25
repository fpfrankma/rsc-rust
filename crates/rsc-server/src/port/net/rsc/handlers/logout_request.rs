// Translated from com.openrsc.server.net.rsc.handlers.LogoutRequest by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub LogoutRequest(LogoutRequestFields): Obj, "com.openrsc.server.net.rsc.handlers.LogoutRequest" [PayloadProcessor] {
    }
    methods {
        PAYLOAD_PROCESSOR_PROCESS_ABSTRACTSTRUCT_PLAYER: fn(&Obj, &AbstractStruct, &Player) = |this, payload, player| LogoutRequest::of(this).process_abstractstruct_player(&payload.cast(), player);
    }
}

impl LogoutRequest {
    pub fn process_abstractstruct_player(&self, payload: &IncomingNoPayloadStruct, player: &Player) {
        if player.can_logout() {
            player.unregister(UnregisterForcefulness::FAIL_IN_COMBAT, &s("Player requested log out"));
        } else {
            ActionSender::send_cant_logout(player);
            if player.get_deny_all_logout_requests() {
                player.player_server_message(MessageType::QUEST, &s("Type @or2@::stayin@whi@ if you would actually like to log out."));
            }
        }
    }
}
