// Translated from com.openrsc.server.event.rsc.impl.combat.scripts.all.ElvargPrayerDrain by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub ElvargPrayerDrain(ElvargPrayerDrainFields): Obj, "com.openrsc.server.event.rsc.impl.combat.scripts.all.ElvargPrayerDrain" [OnCombatStartScript] {
    }
    methods {
        ON_COMBAT_START_SCRIPT_SHOULD_EXECUTE: fn(&Obj, &Mob, &Mob) -> bool = |this, attacker, defender| ElvargPrayerDrain::of(this).should_execute(attacker, defender);
        ON_COMBAT_START_SCRIPT_EXECUTE_SCRIPT: fn(&Obj, &Mob, &Mob) = |this, attacker, defender| ElvargPrayerDrain::of(this).execute_script(attacker, defender);
    }
}

impl ElvargPrayerDrain {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn should_execute(&self, attacker: &Mob, defender: &Mob) -> bool {
        if attacker.is_npc() {
            let attacker_npc: Npc = attacker.cast::<Npc>();
            return attacker_npc.get_id() == NpcId::DRAGON.id();
        } else if defender.is_npc() {
            let defender_npc: Npc = defender.cast::<Npc>();
            return defender_npc.get_id() == NpcId::DRAGON.id();
        }
        return false;
    }
    pub fn execute_script(&self, attacker: &Mob, defender: &Mob) {
        if attacker.is_player() {
            if attacker.get_skills().get_level(Skill::PRAYER().get().id().unwrap()) >= 30 {
                attacker.get_skills().set_level(Skill::PRAYER().get().id().unwrap(), f64::ceil((attacker.get_skills().get_level(Skill::PRAYER().get().id().unwrap()) as f64) * 0.2) as i32);
            } else if attacker.get_skills().get_level(Skill::PRAYER().get().id().unwrap()) > 2 {
                attacker.get_skills().set_level(Skill::PRAYER().get().id().unwrap(), 2);
            } else if attacker.get_skills().get_level(Skill::PRAYER().get().id().unwrap()) == 2 {
                attacker.get_skills().set_level(Skill::PRAYER().get().id().unwrap(), 1);
            }
        } else if defender.is_player() {
            if defender.get_skills().get_level(Skill::PRAYER().get().id().unwrap()) >= 30 {
                defender.get_skills().set_level(Skill::PRAYER().get().id().unwrap(), f64::ceil((defender.get_skills().get_level(Skill::PRAYER().get().id().unwrap()) as f64) * 0.2) as i32);
            } else if defender.get_skills().get_level(Skill::PRAYER().get().id().unwrap()) > 2 {
                defender.get_skills().set_level(Skill::PRAYER().get().id().unwrap(), 2);
            } else if defender.get_skills().get_level(Skill::PRAYER().get().id().unwrap()) == 2 {
                defender.get_skills().set_level(Skill::PRAYER().get().id().unwrap(), 1);
            }
        }
    }
}
