// Translated from com.openrsc.server.event.rsc.impl.combat.scripts.all.Bandit by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Bandit(BanditFields): Obj, "com.openrsc.server.event.rsc.impl.combat.scripts.all.Bandit" [CombatAggroScript, OnCombatStartScript] {
    }
    methods {
        COMBAT_AGGRO_SCRIPT_EXECUTE_SCRIPT: fn(&Obj, &Mob, &Mob) = |this, attacker, victim| Bandit::of(this).execute_script(attacker, victim);
        ON_COMBAT_START_SCRIPT_EXECUTE_SCRIPT: fn(&Obj, &Mob, &Mob) = |this, attacker, victim| Bandit::of(this).execute_script(attacker, victim);
        COMBAT_AGGRO_SCRIPT_SHOULD_EXECUTE: fn(&Obj, &Mob, &Mob) -> bool = |this, attacker, victim| Bandit::of(this).should_execute(attacker, victim);
        ON_COMBAT_START_SCRIPT_SHOULD_EXECUTE: fn(&Obj, &Mob, &Mob) -> bool = |this, attacker, victim| Bandit::of(this).should_execute(attacker, victim);
    }
}

impl Bandit {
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
            Functions::npc_yell(&player, &npc, &arr!([s("You shall not pass")]));
        }
    }
    pub fn should_execute(&self, attacker: &Mob, victim: &Mob) -> bool {
        return attacker.is_npc() && !attacker.cast::<Npc>().executed_aggro_script() && attacker.get_id() == NpcId::BANDIT_AGGRESSIVE.id();
    }
}
