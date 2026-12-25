// Translated from com.openrsc.server.event.rsc.impl.combat.scripts.CombatScript by tools/translate. Do not edit.

use crate::prelude::*;

interface! { pub CombatScript "com.openrsc.server.event.rsc.impl.combat.scripts.CombatScript" [] }

impl CombatScript {
    pub fn execute_script(&self, attacker: &Mob, victim: &Mob) {
        match self.find::<fn(&Obj, &Mob, &Mob)>(COMBAT_SCRIPT_EXECUTE_SCRIPT) {
            Some(found) => found(self.obj_ref(), attacker, victim),
            None => missing("event.rsc.impl.combat.scripts.CombatScript.executeScript(com.openrsc.server.model.entity.Mob,com.openrsc.server.model.entity.Mob)"),
        }
    }
    pub fn should_execute(&self, attacker: &Mob, victim: &Mob) -> bool {
        match self.find::<fn(&Obj, &Mob, &Mob) -> bool>(COMBAT_SCRIPT_SHOULD_EXECUTE) {
            Some(found) => found(self.obj_ref(), attacker, victim),
            None => missing("event.rsc.impl.combat.scripts.CombatScript.shouldExecute(com.openrsc.server.model.entity.Mob,com.openrsc.server.model.entity.Mob)"),
        }
    }
    pub fn should_combat_stop(&self) -> bool {
        match self.find::<fn(&Obj) -> bool>(COMBAT_SCRIPT_SHOULD_COMBAT_STOP) {
            Some(found) => found(self.obj_ref()),
            None => missing("event.rsc.impl.combat.scripts.CombatScript.shouldCombatStop()"),
        }
    }
}
