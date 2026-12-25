// Translated from com.openrsc.server.event.rsc.impl.combat.scripts.all.PlayerPoisonScript by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub PlayerPoisonScript(PlayerPoisonScriptFields): Obj, "com.openrsc.server.event.rsc.impl.combat.scripts.all.PlayerPoisonScript" [CombatSideEffectScript] {
    }
    methods {
        COMBAT_SIDE_EFFECT_SCRIPT_EXECUTE_SCRIPT: fn(&Obj, &Mob, &Mob) = |this, attacker, victim| PlayerPoisonScript::of(this).execute_script(attacker, victim);
        COMBAT_SIDE_EFFECT_SCRIPT_SHOULD_EXECUTE: fn(&Obj, &Mob, &Mob) -> bool = |this, attacker, victim| PlayerPoisonScript::of(this).should_execute(attacker, victim);
        COMBAT_SIDE_EFFECT_SCRIPT_SHOULD_COMBAT_STOP: fn(&Obj) -> bool = |this| PlayerPoisonScript::of(this).should_combat_stop();
    }
}

impl PlayerPoisonScript {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn execute_script(&self, attacker: &Mob, victim: &Mob) {
        if victim.is_player() {
            let player: Player = victim.cast::<Player>();
            if player.is_antidote_protected() {
                return;
            }
            player.set_poison_damage(48);
            player.start_poison_event();
        }
    }
    pub fn should_execute(&self, attacker: &Mob, victim: &Mob) -> bool {
        if attacker.is_player() && victim.is_player() && DataConversions::random(1, 4) == 1 {
            let player: Player = attacker.cast::<Player>();
            if player.get_duel().is_duel_active() {
                return false;
            }
            {
                for i in player.get_carried_items().get_inventory().get_items().each() {
                    if i.get_def(&attacker.get_world()).get_name().to_lower_case().contains(&s("poisoned")) && i.is_wielded() {
                        return true;
                    }
                }
            }
        }
        return false;
    }
    pub fn should_combat_stop(&self) -> bool {
        return false;
    }
}
