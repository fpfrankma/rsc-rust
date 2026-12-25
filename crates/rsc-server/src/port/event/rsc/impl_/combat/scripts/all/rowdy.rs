// Translated from com.openrsc.server.event.rsc.impl.combat.scripts.all.Rowdy by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Rowdy(RowdyFields): Obj, "com.openrsc.server.event.rsc.impl.combat.scripts.all.Rowdy" [CombatAggroScript, OnCombatStartScript] {
    }
    methods {
        COMBAT_AGGRO_SCRIPT_EXECUTE_SCRIPT: fn(&Obj, &Mob, &Mob) = |this, attacker, victim| Rowdy::of(this).execute_script(attacker, victim);
        ON_COMBAT_START_SCRIPT_EXECUTE_SCRIPT: fn(&Obj, &Mob, &Mob) = |this, attacker, victim| Rowdy::of(this).execute_script(attacker, victim);
        COMBAT_AGGRO_SCRIPT_SHOULD_EXECUTE: fn(&Obj, &Mob, &Mob) -> bool = |this, attacker, victim| Rowdy::of(this).should_execute(attacker, victim);
        ON_COMBAT_START_SCRIPT_SHOULD_EXECUTE: fn(&Obj, &Mob, &Mob) -> bool = |this, attacker, victim| Rowdy::of(this).should_execute(attacker, victim);
    }
}

impl Rowdy {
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
            if npc.get_id() == NpcId::ROWDY_GUARD.id() {
                player.message(&s("A nearby guard spots you and decides to give you some trouble."));
                Functions::npc_yell(&player, &npc, &arr!([s("Hey you, are you looking for trouble?")]));
            } else if npc.get_id() == NpcId::ROWDY_SLAVE.id() {
                player.message(&s("A boisterous looking slave looks like he wants to give you some trouble."));
                Functions::npc_yell(&player, &npc, &arr!([s("Oi You! Are you looking at me?")]));
            }
        }
    }
    pub fn should_execute(&self, attacker: &Mob, victim: &Mob) -> bool {
        return attacker.is_npc() && !attacker.cast::<Npc>().executed_aggro_script() && (attacker.get_id() == NpcId::ROWDY_GUARD.id() || attacker.get_id() == NpcId::ROWDY_SLAVE.id());
    }
}
