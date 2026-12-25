// Translated from com.openrsc.server.plugins.authentic.skills.prayer.Prayer by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Prayer(PrayerFields): Obj, "com.openrsc.server.plugins.authentic.skills.prayer.Prayer" [OpLocTrigger] {
    }
    methods {
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, object, command| Prayer::of(this).on_op_loc(player, object, command);
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| Prayer::of(this).block_op_loc(player, obj, command);
    }
}

impl Prayer {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, object: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            let wants_recharge: bool = command.equals_ignore_case(&s("recharge at"));
            let allow_recharge: bool = true;
            if wants_recharge && !allow_recharge {
                player.message(&s("World does not feature prayers!"));
            } else if wants_recharge && allow_recharge {
                let max_pray: i32 = Functions::get_max_level(player, Skill::PRAYER().get().id().unwrap()) + (if object.get_id() == 200 { 2 } else { 0 });
                if Functions::get_current_level(player, Skill::PRAYER().get().id().unwrap()) == max_pray {
                    player.player_server_message(MessageType::QUEST, &s("You already have full prayer points"));
                    player.set_prayer_state_points(max_pray * 120);
                } else {
                    player.player_server_message(MessageType::QUEST, &s("You recharge your prayer points"));
                    player.play_sound(&s("recharge"));
                    let send_update: bool = player.get_client_limitations().f().supports_skill_update.get();
                    if Functions::get_current_level(player, Skill::PRAYER().get().id().unwrap()) < max_pray {
                        player.get_skills().set_level_3(Skill::PRAYER().get().id().unwrap(), max_pray, send_update);
                        if !send_update {
                            player.get_skills().send_update_all();
                        }
                    }
                }
            }
            if wants_recharge && (object.get_id() == 625 && object.get_y() == 3573) {
                Functions::delay().await;
                Functions::mes(&arr!([s("Suddenly a trapdoor opens beneath you")]));
                Functions::delay_1(3).await;
                player.teleport(608, 3525);
            }
        })
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        return command.equals(&s("recharge at"));
    }
}
