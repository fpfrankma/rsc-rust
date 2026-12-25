// Translated from com.openrsc.server.net.rsc.handlers.PrivacySettingHandler by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub PrivacySettingHandler(PrivacySettingHandlerFields): Obj, "com.openrsc.server.net.rsc.handlers.PrivacySettingHandler" [PayloadProcessor] {
    }
    methods {
        PAYLOAD_PROCESSOR_PROCESS_ABSTRACTSTRUCT_PLAYER: fn(&Obj, &AbstractStruct, &Player) = |this, payload, player| PrivacySettingHandler::of(this).process_abstractstruct_player(&payload.cast(), player);
    }
}

impl PrivacySettingHandler {
    pub fn process_abstractstruct_player(&self, payload: &IncomingPrivacySettingsStruct, player: &Player) {
        let new_settings: Array<i8> = Array::<i8>::new(5);
        new_settings.set(0, payload.f().block_chat.get() as i8);
        new_settings.set(1, payload.f().block_private.get() as i8);
        new_settings.set(2, payload.f().block_trade.get() as i8);
        new_settings.set(3, payload.f().block_duel.get() as i8);
        new_settings.set(4, payload.f().hide_status.get() as i8);
        for i in 0..5 {
            player.get_settings().set_privacy_setting(i, new_settings.at(i));
        }
    }
}
