// Translated from com.openrsc.server.event.rsc.impl.combat.scripts.all.SalarinTheTwistedDrain by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub SalarinTheTwistedDrain(SalarinTheTwistedDrainFields): Obj, "com.openrsc.server.event.rsc.impl.combat.scripts.all.SalarinTheTwistedDrain" [CombatAggroScript, OnCombatStartScript] {
    }
    methods {
        COMBAT_AGGRO_SCRIPT_SHOULD_EXECUTE: fn(&Obj, &Mob, &Mob) -> bool = |this, attacker, defender| SalarinTheTwistedDrain::of(this).should_execute(attacker, defender);
        ON_COMBAT_START_SCRIPT_SHOULD_EXECUTE: fn(&Obj, &Mob, &Mob) -> bool = |this, attacker, defender| SalarinTheTwistedDrain::of(this).should_execute(attacker, defender);
        COMBAT_AGGRO_SCRIPT_EXECUTE_SCRIPT: fn(&Obj, &Mob, &Mob) = |this, attacker, defender| SalarinTheTwistedDrain::of(this).execute_script(attacker, defender);
        ON_COMBAT_START_SCRIPT_EXECUTE_SCRIPT: fn(&Obj, &Mob, &Mob) = |this, attacker, defender| SalarinTheTwistedDrain::of(this).execute_script(attacker, defender);
    }
}

impl SalarinTheTwistedDrain {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn should_execute(&self, attacker: &Mob, defender: &Mob) -> bool {
        return attacker.is_npc() && !attacker.cast::<Npc>().executed_aggro_script() && attacker.get_id() == NpcId::SALARIN_THE_TWISTED.id();
    }
    pub fn execute_script(&self, attacker: &Mob, defender: &Mob) {
        if attacker.is_npc() {
            let player: Player = defender.cast::<Player>();
            let npc: Npc = attacker.cast::<Npc>();
            npc.get_update_flags().set_chat_message(&ChatMessage::new_mob_string_mob(&npc, &s("Amshalaraz Nithcosh dimarilo"), &player));
            player.message(&s("You suddenly feel much weaker"));
            let stats: Array<i32> = arr!([Skill::ATTACK().get().id().unwrap(), Skill::STRENGTH().get().id().unwrap()]);
            let send_update: bool = player.get_client_limitations().f().supports_skill_update.get();
            for affected_stat in stats.each() {
                let lower_by: i32 = f64::floor(((player.get_skills().get_level(affected_stat) + 20) as f64) * 0.5) as i32;
                let new_stat: i32 = i32::max(0, player.get_skills().get_level(affected_stat) - lower_by);
                player.get_skills().set_level_3(affected_stat, new_stat, send_update);
            }
            if !send_update {
                player.get_skills().send_update_all();
            }
        }
    }
}
