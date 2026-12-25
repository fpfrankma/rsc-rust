// Translated from com.openrsc.server.plugins.shared.AttackPlayer by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub AttackPlayer(AttackPlayerFields): Obj, "com.openrsc.server.plugins.shared.AttackPlayer" [] {
    }
    methods {
    }
}

impl AttackPlayer {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn attack_prevented(player: &Player, affected_mob: &Player) -> bool {
        let mut prevented: bool = false;
        return prevented;
    }
    pub fn ifnearvisnpc_(player: &Player, npc_id: i32, radius: i32) -> Npc {
        let npcs_in_view: List<Npc> = player.get_view_area().get_npcs_in_view();
        let mut closest_npc: Npc = null();
        for next in 0..radius {
            for n in npcs_in_view.each() {
                if n.get_id() == npc_id && n.within_range_point_int(&player.get_location(), next) && !n.is_busy() {
                    closest_npc = n.clone();
                }
            }
        }
        return closest_npc.clone();
    }
}
