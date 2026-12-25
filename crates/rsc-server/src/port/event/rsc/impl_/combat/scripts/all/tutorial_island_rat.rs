// Translated from com.openrsc.server.event.rsc.impl.combat.scripts.all.TutorialIslandRat by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub TutorialIslandRat(TutorialIslandRatFields): Obj, "com.openrsc.server.event.rsc.impl.combat.scripts.all.TutorialIslandRat" [CombatScript] {
    }
    methods {
        COMBAT_SCRIPT_EXECUTE_SCRIPT: fn(&Obj, &Mob, &Mob) = |this, attacker, victim| TutorialIslandRat::of(this).execute_script(attacker, victim);
        COMBAT_SCRIPT_SHOULD_EXECUTE: fn(&Obj, &Mob, &Mob) -> bool = |this, attacker, victim| TutorialIslandRat::of(this).should_execute(attacker, victim);
        COMBAT_SCRIPT_SHOULD_COMBAT_STOP: fn(&Obj) -> bool = |this| TutorialIslandRat::of(this).should_combat_stop();
    }
}

impl TutorialIslandRat {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn execute_script(&self, attacker: &Mob, victim: &Mob) {
        attacker.damage(attacker.get_skills().get_level(Skill::HITS().get().id().unwrap()));
    }
    pub fn should_execute(&self, attacker: &Mob, victim: &Mob) -> bool {
        if attacker.is_npc() {
            return attacker.get_id() == NpcId::RAT_TUTORIAL.id() && victim.get_skills().get_level(Skill::HITS().get().id().unwrap()) <= 3;
        }
        return false;
    }
    pub fn should_combat_stop(&self) -> bool {
        return false;
    }
}
