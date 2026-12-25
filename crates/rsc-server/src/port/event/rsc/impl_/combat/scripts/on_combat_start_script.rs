// Translated from com.openrsc.server.event.rsc.impl.combat.scripts.OnCombatStartScript by tools/translate. Do not edit.

use crate::prelude::*;

interface! { pub OnCombatStartScript "com.openrsc.server.event.rsc.impl.combat.scripts.OnCombatStartScript" [] }

impl OnCombatStartScript {
    pub fn should_execute(&self, attacker: &Mob, defender: &Mob) -> bool {
        match self.find::<fn(&Obj, &Mob, &Mob) -> bool>(ON_COMBAT_START_SCRIPT_SHOULD_EXECUTE) {
            Some(found) => found(self.obj_ref(), attacker, defender),
            None => missing("event.rsc.impl.combat.scripts.OnCombatStartScript.shouldExecute(com.openrsc.server.model.entity.Mob,com.openrsc.server.model.entity.Mob)"),
        }
    }
    pub fn execute_script(&self, attacker: &Mob, defender: &Mob) {
        match self.find::<fn(&Obj, &Mob, &Mob)>(ON_COMBAT_START_SCRIPT_EXECUTE_SCRIPT) {
            Some(found) => found(self.obj_ref(), attacker, defender),
            None => missing("event.rsc.impl.combat.scripts.OnCombatStartScript.executeScript(com.openrsc.server.model.entity.Mob,com.openrsc.server.model.entity.Mob)"),
        }
    }
}
