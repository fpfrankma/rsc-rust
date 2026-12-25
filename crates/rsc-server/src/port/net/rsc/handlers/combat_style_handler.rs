// Translated from com.openrsc.server.net.rsc.handlers.CombatStyleHandler by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub CombatStyleHandler(CombatStyleHandlerFields): Obj, "com.openrsc.server.net.rsc.handlers.CombatStyleHandler" [PayloadProcessor] {
    }
    methods {
        PAYLOAD_PROCESSOR_PROCESS_ABSTRACTSTRUCT_PLAYER: fn(&Obj, &AbstractStruct, &Player) = |this, payload, player| CombatStyleHandler::of(this).process_abstractstruct_player(&payload.cast(), player);
    }
}

impl CombatStyleHandler {
    pub fn process_abstractstruct_player(&self, payload: &IncomingCombatStyleStruct, player: &Player) {
        let style: i32 = payload.f().style.get();
        if style < ConstantsSkills::CONTROLLED_MODE || style > ConstantsSkills::DEFENSIVE_MODE {
            player.set_suspicious_player(true, &s("style handler style < 0 or style > 3"));
            return;
        }
        player.set_combat_style(style);
    }
}
