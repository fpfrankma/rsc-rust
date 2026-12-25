// Translated from com.openrsc.server.plugins.authentic.quests.members.legendsquest.obstacles.LegendsQuestGates by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub LegendsQuestGates(LegendsQuestGatesFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.legendsquest.obstacles.LegendsQuestGates" [OpLocTrigger] {
    }
    methods {
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| LegendsQuestGates::of(this).block_op_loc(player, obj, command);
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, command| LegendsQuestGates::of(this).on_op_loc(player, obj, command);
    }
}

impl LegendsQuestGates {
    pub const LEGENDS_HALL_DOOR: i32 = 1080;
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        return obj.get_id() == LegendsQuestGates::LEGENDS_HALL_DOOR;
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == LegendsQuestGates::LEGENDS_HALL_DOOR {
                if command.equals_ignore_case(&s("open")) {
                    if player.get_quest_stage(ServerConstantsQuests::LEGENDS_QUEST) >= 11 || player.get_quest_stage(ServerConstantsQuests::LEGENDS_QUEST) == -1 {
                        Functions::do_door_3(obj, player, 497);
                        player.message(&s("You open the impressive wooden doors."));
                        if player.get_y() <= 539 {
                            player.teleport(513, 541);
                        } else {
                            player.teleport(513, 539);
                        }
                    } else {
                        Functions::mes(&arr!([s("You need to complete the Legends Guild Quest")]));
                        Functions::delay_1(2).await;
                        Functions::mes(&arr!([s("before you can enter the Legends Guild")]));
                        Functions::delay_1(2).await;
                    }
                } else if command.equals_ignore_case(&s("search")) {
                    player.message(&s("Nothing interesting happens"));
                }
            }
        })
    }
}
