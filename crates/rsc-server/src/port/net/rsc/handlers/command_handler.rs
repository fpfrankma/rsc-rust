// Translated from com.openrsc.server.net.rsc.handlers.CommandHandler by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub CommandHandler(CommandHandlerFields): Obj, "com.openrsc.server.net.rsc.handlers.CommandHandler" [PayloadProcessor] {
    }
    methods {
        PAYLOAD_PROCESSOR_PROCESS_ABSTRACTSTRUCT_PLAYER: fn(&Obj, &AbstractStruct, &Player) = |this, payload, player| CommandHandler::of(this).process_abstractstruct_player(&payload.cast(), player);
    }
}

impl CommandHandler {
    pub fn process_abstractstruct_player(&self, payload: &CommandStruct, player: &Player) {
        if System::current_time_millis() - player.get_last_command() < 1000 && !player.is_admin() {
            player.message(&cat!(player.get_config().f().message_prefix.get(), "There's a second delay between using commands"));
        } else {
            let s_: Str = payload.f().command.get();
            CommandHandler::handle_command_string(player, &s_);
        }
    }
    pub fn handle_command_string(player: &Player, s_: &Str) {
        let first_space: i32 = s_.index_of(&s(" "));
        let mut cmd: Str = s_.clone();
        let mut args: Array<Str> = Array::<Str>::new(0);
        if first_space != -1 {
            cmd = s_.substring(0, first_space).trim();
            args = s_.substring_from(first_space + 1).trim().split(&s(" "));
        }
        player.get_world().get_server().get_plugin_handler().up::<IPluginHandler>().handle_plugin_3(CommandTrigger::CLASS, player, &arr!([player.obj(), cmd.to_lower_case().obj(), args.obj()]));
    }
}
