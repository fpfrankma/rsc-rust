// Translated from com.openrsc.server.net.rsc.handlers.ReportHandler by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub ReportHandler(ReportHandlerFields): Obj, "com.openrsc.server.net.rsc.handlers.ReportHandler" [PayloadProcessor] {
    }
    methods {
        PAYLOAD_PROCESSOR_PROCESS_ABSTRACTSTRUCT_PLAYER: fn(&Obj, &AbstractStruct, &Player) = |this, payload, player| ReportHandler::of(this).process_abstractstruct_player(&payload.cast(), player);
    }
}

impl ReportHandler {
    pub fn process_abstractstruct_player(&self, payload: &ReportStruct, player: &Player) {
        let mut player_name: Str = null();
        player_name = payload.f().target_player_name.get();
        let reason: i8 = payload.f().reason.get();
        let suggests_or_mutes: i8 = payload.f().suggests_or_mutes.get();
        if player_name.equals_ignore_case(&player.get_username()) {
            player.message(&s("You can't report yourself!!"));
            return;
        }
        if player_name.is_empty() {
            player.message(&s("You must enter a name to report."));
            return;
        }
        if (reason as i32) != 4 && (reason as i32) != 6 && (reason as i32) != 8 + 64 && (reason as i32) != 6 + 64 && (reason as i32) != 4 + 32 && (reason as i32) != 5 + 32 && (reason as i32) != 6 + 32 && (reason as i32) != 7 + 32 && (reason as i32) != 12 + 32 {
            let i: Iter<Snapshot> = player.get_world().get_snapshots().iterator();
            let mut found_player: bool = false;
            if i.has_next() {
                while i.has_next() {
                    let s_: Snapshot = i.next();
                    if System::current_time_millis() - s_.get_timestamp() > 60000 {
                        player.message(&s("For that rule you can only report players who have spoken or traded recently."));
                        return;
                    }
                    if s_.get_owner().equals_ignore_case(&player_name) {
                        found_player = true;
                        break;
                    }
                }
                if !found_player {
                    player.message(&s("For that rule you can only report players who have spoken or traded recently."));
                    return;
                }
            } else {
                player.message(&s("For that rule you can only report players who have spoken or traded recently."));
                return;
            }
        }
        if !player.can_report() {
            player.message(&s("You already sent an abuse report under 60 secs ago! Do not abuse this system!"));
            return;
        }
        let player_exists: bool = player.get_world().get_server().get_database().player_exists_string(&player_name);
        if !player_exists {
            player.message(&s("Invalid player name."));
            return;
        }
        player.message(&s("Thank-you, your abuse report has been received."));
        let report_message: Str = cat!(player.get_username(), " reported ", player_name, " for \"", Constants::reportReasons().get().get_or_default(&Some(reason as i32), &s("Unknown Reason")), "\"");
        let game_report: GameReport = GameReport::new(player, &player_name, reason, (suggests_or_mutes as i32) != 0, player.is_mod());
        player.set_last_report();
        if (suggests_or_mutes as i32) != 0 && player.is_mod() {
            self.mute_command(player, &cat!("mute ", player_name, " -1"));
        }
    }
    pub fn mute_command(&self, player: &Player, s_: &Str) {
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
