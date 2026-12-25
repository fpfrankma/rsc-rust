// Translated from com.openrsc.server.net.rsc.handlers.WalkRequest by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub WalkRequest(WalkRequestFields): Obj, "com.openrsc.server.net.rsc.handlers.WalkRequest" [PayloadProcessor] {
    }
    methods {
        PAYLOAD_PROCESSOR_PROCESS_ABSTRACTSTRUCT_PLAYER: fn(&Obj, &AbstractStruct, &Player) = |this, payload, player| WalkRequest::of(this).process_abstractstruct_player(&payload.cast(), player);
    }
}

impl WalkRequest {
    pub fn process_abstractstruct_player(&self, payload: &WalkStruct, player: &Player) {
        let packet_opcode: OpcodeIn = payload.get_opcode().cast::<OpcodeIn>();
        if player.is_busy() && player.get_menu_handler().is_null() {
            return;
        }
        if player.in_combat() {
            if packet_opcode == OpcodeIn::WALK_TO_POINT {
                let opponent: Mob = player.get_opponent();
                if opponent.is_null() {
                    player.set_suspicious_player(true, &s("walk request null opponent"));
                    return;
                }
                if opponent.get_hits_made() >= 3 {
                    if player.get_duel().is_duel_active() && player.get_duel().get_duel_setting(0) {
                        player.message(&s("You cannot retreat from this duel!"));
                        return;
                    }
                    if player.get_duel().is_duel_active() {
                        if !player.get_attribute_2(&s("projectile"), &null::<Object>()).is_null() {
                            let projectile_event: ProjectileEvent = player.get_attribute::<ProjectileEvent>(&s("projectile"));
                            projectile_event.set_canceled(true);
                        }
                    }
                    opponent.set_last_opponent(&opponent.get_opponent());
                    player.set_last_opponent(&player.get_opponent());
                    player.set_combat_timer();
                    if player.get_opponent().is_player() {
                        let victim_player: Player = player.get_opponent().cast::<Player>();
                        victim_player.message(&s("Your opponent is retreating!"));
                        ActionSender::send_sound(&victim_player, &s("retreat"));
                        victim_player.set_ran_away_timer();
                    }
                    player.set_last_combat_state(CombatState::RUNNING);
                    if opponent.is_player() {
                        opponent.set_last_combat_state(CombatState::RUNNING);
                        opponent.reset_combat_event();
                        opponent.set_ran_away_timer();
                    } else {
                        opponent.set_last_combat_state(CombatState::WAITING);
                    }
                    player.reset_combat_event();
                    player.set_ran_away_timer();
                    ActionSender::send_sound(player, &s("retreat"));
                    if opponent.is_npc() {
                        player.get_world().get_server().get_plugin_handler().up::<IPluginHandler>().handle_plugin_3(EscapeNpcTrigger::CLASS, player, &arr!([player.obj(), opponent.cast::<Npc>().obj()]));
                    }
                } else {
                    player.message(&s("You can't retreat during the first 3 rounds of combat"));
                    return;
                }
            } else {
                return;
            }
        }
        player.reset_all();
        player.reset_path();
        let first_step_x: i32 = payload.f().first_step.get().get_x();
        let first_step_y: i32 = payload.f().first_step.get().get_y();
        let path_type: PathPathType = if packet_opcode == OpcodeIn::WALK_TO_POINT { PathPathType::WALK_TO_POINT } else { PathPathType::WALK_TO_ENTITY };
        let path: Path = Path::new(player, path_type);
        {
            path.add_step(first_step_x, first_step_y);
            for step in payload.f().steps.get().each() {
                path.add_step(first_step_x + step.get_x(), first_step_y + step.get_y());
            }
            path.finish();
        }
        player.get_walking_queue().set_path(&path);
    }
}
