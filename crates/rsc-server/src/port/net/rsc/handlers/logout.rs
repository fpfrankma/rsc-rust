// Translated from com.openrsc.server.net.rsc.handlers.Logout by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Logout(LogoutFields): Obj, "com.openrsc.server.net.rsc.handlers.Logout" [PayloadProcessor] {
    }
    methods {
        PAYLOAD_PROCESSOR_PROCESS_ABSTRACTSTRUCT_PLAYER: fn(&Obj, &AbstractStruct, &Player) = |this, payload, player| Logout::of(this).process_abstractstruct_player(&payload.cast(), player);
    }
}

impl Logout {
    pub fn process_abstractstruct_player(&self, payload: &IncomingNoPayloadStruct, player: &Player) {
        if player.can_logout() {
            player.get_world().get_server().get_plugin_handler().up::<IPluginHandler>().handle_plugin_3(PlayerLogoutTrigger::CLASS, player, &arr!([player.obj()]));
            player.unregister(UnregisterForcefulness::FAIL_IN_COMBAT, &s("Player logged out"));
        } else {
            if player.get_deny_all_logout_requests() {
                player.player_server_message(MessageType::QUEST, &s("Type @or2@::stayin@whi@ if you would actually like to log out."));
            }
        }
    }
}
