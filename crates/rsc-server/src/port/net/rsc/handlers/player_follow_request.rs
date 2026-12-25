// Translated from com.openrsc.server.net.rsc.handlers.PlayerFollowRequest by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub PlayerFollowRequest(PlayerFollowRequestFields): Obj, "com.openrsc.server.net.rsc.handlers.PlayerFollowRequest" [PayloadProcessor] {
    }
    methods {
        PAYLOAD_PROCESSOR_PROCESS_ABSTRACTSTRUCT_PLAYER: fn(&Obj, &AbstractStruct, &Player) = |this, payload, player| PlayerFollowRequest::of(this).process_abstractstruct_player(&payload.cast(), player);
    }
}

impl PlayerFollowRequest {
    pub fn process_abstractstruct_player(&self, payload: &TargetMobStruct, player: &Player) {
        let affected_player: Player = player.get_world().get_player(payload.f().server_index.get());
        if affected_player.is_null() {
            player.set_suspicious_player(true, &s("tried following null player"));
            return;
        }
        if player.in_combat() {
            return;
        }
        if player.get_duel().is_dueling() {
            return;
        }
        if player.is_busy() {
            player.reset_path();
            return;
        }
        if !affected_player.can_be_reattacked() {
            return;
        }
        player.reset_all();
        player.set_following_2(&affected_player, 1);
        player.message(&cat!("Following ", affected_player.get_username()));
    }
}
