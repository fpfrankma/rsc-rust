// Translated from com.openrsc.server.event.rsc.impl.combat.scripts.all.BlackKnight by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub BlackKnight(BlackKnightFields): Obj, "com.openrsc.server.event.rsc.impl.combat.scripts.all.BlackKnight" [CombatAggroScript] {
    }
    methods {
        COMBAT_AGGRO_SCRIPT_EXECUTE_SCRIPT: fn(&Obj, &Mob, &Mob) = |this, attacker, victim| BlackKnight::of(this).execute_script(attacker, victim);
        COMBAT_AGGRO_SCRIPT_SHOULD_EXECUTE: fn(&Obj, &Mob, &Mob) -> bool = |this, attacker, victim| BlackKnight::of(this).should_execute(attacker, victim);
    }
}

impl BlackKnight {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn execute_script(&self, attacker: &Mob, victim: &Mob) {
        if attacker.is_npc() {
            let player: Player = victim.cast::<Player>();
            let npc: Npc = attacker.cast::<Npc>();
            Functions::npc_yell(&player, &npc, &arr!([s("Die intruder!!")]));
        }
    }
    pub fn should_execute(&self, attacker: &Mob, victim: &Mob) -> bool {
        return attacker.is_npc() && !attacker.cast::<Npc>().executed_aggro_script() && attacker.get_id() == NpcId::BLACK_KNIGHT.id();
    }
}
