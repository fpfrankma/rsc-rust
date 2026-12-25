// Translated from com.openrsc.server.plugins.authentic.misc.SewerValve by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub SewerValve(SewerValveFields): Obj, "com.openrsc.server.plugins.authentic.misc.SewerValve" [OpLocTrigger] {
    }
    methods {
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, command| SewerValve::of(this).on_op_loc(player, obj, command);
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| SewerValve::of(this).block_op_loc(player, obj, command);
    }
}

impl SewerValve {
    pub const SEWER_VALVE_1: i32 = 412;
    pub const SEWER_VALVE_2: i32 = 413;
    pub const SEWER_VALVE_3: i32 = 414;
    pub const SEWER_VALVE_4: i32 = 415;
    pub const SEWER_VALVE_5: i32 = 416;
    pub const LOG_RAFT: i32 = 432;
    pub const LOG_RAFT_BACK: i32 = 433;
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == SewerValve::SEWER_VALVE_1 || obj.get_id() == SewerValve::SEWER_VALVE_2 || obj.get_id() == SewerValve::SEWER_VALVE_3 || obj.get_id() == SewerValve::SEWER_VALVE_4 || obj.get_id() == SewerValve::SEWER_VALVE_5 {
                if command.equals_ignore_case(&s("turn left")) {
                    player.message(&s("you turn the large metal"));
                    player.message(&s("valve to the left"));
                    player.message(&s("beneath the soil you can"));
                    player.message(&s("hear the gushing of water"));
                    if obj.get_id() == SewerValve::SEWER_VALVE_1 && player.get_cache().has_key(&s("VALVE_1_RIGHT")) {
                        player.get_cache().remove(&s("VALVE_1_RIGHT"));
                    }
                    if obj.get_id() == SewerValve::SEWER_VALVE_2 && !player.get_cache().has_key(&s("VALVE_2_LEFT")) {
                        player.get_cache().store(&s("VALVE_2_LEFT"), Some(true));
                    }
                    if obj.get_id() == SewerValve::SEWER_VALVE_3 && player.get_cache().has_key(&s("VALVE_3_RIGHT")) {
                        player.get_cache().remove(&s("VALVE_3_RIGHT"));
                    }
                    if obj.get_id() == SewerValve::SEWER_VALVE_4 && player.get_cache().has_key(&s("VALVE_4_RIGHT")) {
                        player.get_cache().remove(&s("VALVE_4_RIGHT"));
                    }
                    if obj.get_id() == SewerValve::SEWER_VALVE_5 && !player.get_cache().has_key(&s("VALVE_5_LEFT")) {
                        player.get_cache().store(&s("VALVE_5_LEFT"), Some(true));
                    }
                } else if command.equals_ignore_case(&s("turn right")) {
                    player.message(&s("you turn the large metal"));
                    player.message(&s("valve to the right"));
                    player.message(&s("beneath the soil you can"));
                    player.message(&s("hear the gushing of water"));
                    if obj.get_id() == SewerValve::SEWER_VALVE_1 && !player.get_cache().has_key(&s("VALVE_1_RIGHT")) {
                        player.get_cache().store(&s("VALVE_1_RIGHT"), Some(true));
                    }
                    if obj.get_id() == SewerValve::SEWER_VALVE_2 && player.get_cache().has_key(&s("VALVE_2_LEFT")) {
                        player.get_cache().remove(&s("VALVE_2_LEFT"));
                    }
                    if obj.get_id() == SewerValve::SEWER_VALVE_3 && !player.get_cache().has_key(&s("VALVE_3_RIGHT")) {
                        player.get_cache().store(&s("VALVE_3_RIGHT"), Some(true));
                    }
                    if obj.get_id() == SewerValve::SEWER_VALVE_4 && !player.get_cache().has_key(&s("VALVE_4_RIGHT")) {
                        player.get_cache().store(&s("VALVE_4_RIGHT"), Some(true));
                    }
                    if obj.get_id() == SewerValve::SEWER_VALVE_5 && player.get_cache().has_key(&s("VALVE_5_LEFT")) {
                        player.get_cache().remove(&s("VALVE_5_LEFT"));
                    }
                }
            }
            if obj.get_id() == SewerValve::LOG_RAFT {
                Functions::mes(&arr!([s("you carefully board the small raft")]));
                Functions::delay_1(3).await;
                if player.get_cache().has_key(&s("VALVE_1_RIGHT")) && player.get_cache().has_key(&s("VALVE_2_LEFT")) && player.get_cache().has_key(&s("VALVE_3_RIGHT")) && player.get_cache().has_key(&s("VALVE_4_RIGHT")) && player.get_cache().has_key(&s("VALVE_5_LEFT")) {
                    player.teleport(587, 3411);
                    player.message(&s("the raft washes up the sewer, the sewer passages end here"));
                } else if player.get_cache().has_key(&s("VALVE_1_RIGHT")) && player.get_cache().has_key(&s("VALVE_2_LEFT")) && player.get_cache().has_key(&s("VALVE_3_RIGHT")) && player.get_cache().has_key(&s("VALVE_4_RIGHT")) {
                    player.teleport(600, 3409);
                    player.message(&s("the raft washes up the sewer, and stops at the fifth island"));
                    player.message(&s("You need to find the right combination"));
                    player.message(&s("of the 5 sewer valves above to get further"));
                } else if player.get_cache().has_key(&s("VALVE_1_RIGHT")) && player.get_cache().has_key(&s("VALVE_2_LEFT")) && player.get_cache().has_key(&s("VALVE_3_RIGHT")) {
                    player.teleport(622, 3410);
                    player.message(&s("the raft washes up the sewer, and stops at the fourth island"));
                    player.message(&s("You need to find the right combination"));
                    player.message(&s("of the 5 sewer valves above to get further"));
                } else if player.get_cache().has_key(&s("VALVE_1_RIGHT")) && player.get_cache().has_key(&s("VALVE_2_LEFT")) {
                    player.teleport(622, 3422);
                    player.message(&s("the raft washes up the sewer, and stops at the third island"));
                    player.message(&s("You need to find the right combination"));
                    player.message(&s("of the 5 sewer valves above to get further"));
                } else if player.get_cache().has_key(&s("VALVE_1_RIGHT")) {
                    player.teleport(622, 3434);
                    player.message(&s("the raft washes up the sewer, and stops at the second island"));
                    player.message(&s("You need to find the right combination"));
                    player.message(&s("of the 5 sewer valves above to get further"));
                } else {
                    player.teleport(621, 3465);
                    player.message(&s("the raft washes up the sewer, and stops at the first island"));
                    player.message(&s("You need to find the right combination"));
                    player.message(&s("of the 5 sewer valves above to get further"));
                }
            }
            if obj.get_id() == SewerValve::LOG_RAFT_BACK {
                player.message(&s("the raft floats down the sewers"));
                player.message(&s("to the cave entrance"));
                player.teleport(620, 3478);
            }
        })
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        return obj.get_id() == SewerValve::SEWER_VALVE_1 || obj.get_id() == SewerValve::SEWER_VALVE_2 || obj.get_id() == SewerValve::SEWER_VALVE_3 || obj.get_id() == SewerValve::SEWER_VALVE_4 || obj.get_id() == SewerValve::SEWER_VALVE_5 || obj.get_id() == SewerValve::LOG_RAFT || obj.get_id() == SewerValve::LOG_RAFT_BACK;
    }
}
