// Translated from com.openrsc.server.event.rsc.impl.combat.scripts.all.KingBlackDragonPrayerDrain by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub KingBlackDragonPrayerDrain(KingBlackDragonPrayerDrainFields): Obj, "com.openrsc.server.event.rsc.impl.combat.scripts.all.KingBlackDragonPrayerDrain" [OnCombatStartScript] {
    }
    methods {
        ON_COMBAT_START_SCRIPT_SHOULD_EXECUTE: fn(&Obj, &Mob, &Mob) -> bool = |this, attacker, defender| KingBlackDragonPrayerDrain::of(this).should_execute(attacker, defender);
        ON_COMBAT_START_SCRIPT_EXECUTE_SCRIPT: fn(&Obj, &Mob, &Mob) = |this, attacker, defender| KingBlackDragonPrayerDrain::of(this).execute_script(attacker, defender);
    }
}

impl KingBlackDragonPrayerDrain {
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
            return attacker_npc.get_id() == NpcId::KING_BLACK_DRAGON.id();
        } else if defender.is_npc() {
            let defender_npc: Npc = defender.cast::<Npc>();
            return defender_npc.get_id() == NpcId::KING_BLACK_DRAGON.id();
        }
        return false;
    }
    pub fn execute_script(&self, attacker: &Mob, defender: &Mob) {
        if attacker.is_player() {
            if attacker.get_skills().get_level(Skill::PRAYER().get().id().unwrap()) > 1 {
                attacker.get_skills().set_level(Skill::PRAYER().get().id().unwrap(), f64::ceil((attacker.get_skills().get_level(Skill::PRAYER().get().id().unwrap()) as f64) * 0.04) as i32);
            }
        } else if defender.is_player() {
            if defender.get_skills().get_level(Skill::PRAYER().get().id().unwrap()) > 1 {
                defender.get_skills().set_level(Skill::PRAYER().get().id().unwrap(), f64::ceil((defender.get_skills().get_level(Skill::PRAYER().get().id().unwrap()) as f64) * 0.04) as i32);
            }
        }
    }
}
