// Translated from com.openrsc.server.net.rsc.handlers.MenuReplyHandler by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub MenuReplyHandler(MenuReplyHandlerFields): Obj, "com.openrsc.server.net.rsc.handlers.MenuReplyHandler" [PayloadProcessor] {
    }
    methods {
        PAYLOAD_PROCESSOR_PROCESS_ABSTRACTSTRUCT_PLAYER: fn(&Obj, &AbstractStruct, &Player) = |this, payload, player| MenuReplyHandler::of(this).process_abstractstruct_player(&payload.cast(), player);
    }
}

impl MenuReplyHandler {
    pub fn process_abstractstruct_player(&self, payload: &IncomingMenuOptionStruct, player: &Player) {
        let menu_handler: MenuOptionListener = player.get_menu_handler();
        let option: i32 = payload.f().option.get();
        if !player.get_menu().is_null() {
            player.get_menu().handle_reply(player, option);
        } else if !menu_handler.is_null() {
            if option == -1 {
                menu_handler.handle_reply(option, &null());
                return;
            }
            let reply: Str = if option == 30 { s("") } else { menu_handler.get_option(option) };
            player.reset_menu_handler();
            if reply.is_null() {
                player.set_suspicious_player(true, &s("menu reply with null reply"));
            } else {
                menu_handler.handle_reply(option, &reply);
            }
        }
    }
}
