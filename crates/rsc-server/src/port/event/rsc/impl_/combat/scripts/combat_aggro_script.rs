// Translated from com.openrsc.server.event.rsc.impl.combat.scripts.CombatAggroScript by tools/translate. Do not edit.

use crate::prelude::*;

interface! { pub CombatAggroScript "com.openrsc.server.event.rsc.impl.combat.scripts.CombatAggroScript" [] }

impl CombatAggroScript {
    pub fn execute_script(&self, attacker: &Mob, victim: &Mob) {
        match self.find::<fn(&Obj, &Mob, &Mob)>(COMBAT_AGGRO_SCRIPT_EXECUTE_SCRIPT) {
            Some(found) => found(self.obj_ref(), attacker, victim),
            None => missing("event.rsc.impl.combat.scripts.CombatAggroScript.executeScript(com.openrsc.server.model.entity.Mob,com.openrsc.server.model.entity.Mob)"),
        }
    }
    pub fn should_execute(&self, attacker: &Mob, victim: &Mob) -> bool {
        match self.find::<fn(&Obj, &Mob, &Mob) -> bool>(COMBAT_AGGRO_SCRIPT_SHOULD_EXECUTE) {
            Some(found) => found(self.obj_ref(), attacker, victim),
            None => missing("event.rsc.impl.combat.scripts.CombatAggroScript.shouldExecute(com.openrsc.server.model.entity.Mob,com.openrsc.server.model.entity.Mob)"),
        }
    }
}
