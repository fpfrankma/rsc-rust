// Translated from com.openrsc.server.event.rsc.impl.combat.scripts.all.NpcPoisonPlayerScript by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub NpcPoisonPlayerScript(NpcPoisonPlayerScriptFields): Obj, "com.openrsc.server.event.rsc.impl.combat.scripts.all.NpcPoisonPlayerScript" [CombatSideEffectScript] {
    }
    methods {
        COMBAT_SIDE_EFFECT_SCRIPT_EXECUTE_SCRIPT: fn(&Obj, &Mob, &Mob) = |this, attacker, victim| NpcPoisonPlayerScript::of(this).execute_script(attacker, victim);
        COMBAT_SIDE_EFFECT_SCRIPT_SHOULD_EXECUTE: fn(&Obj, &Mob, &Mob) -> bool = |this, attacker, victim| NpcPoisonPlayerScript::of(this).should_execute(attacker, victim);
        COMBAT_SIDE_EFFECT_SCRIPT_SHOULD_COMBAT_STOP: fn(&Obj) -> bool = |this| NpcPoisonPlayerScript::of(this).should_combat_stop();
    }
}

impl NpcPoisonPlayerScript {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn execute_script(&self, attacker: &Mob, victim: &Mob) {
        victim.set_poison_damage(attacker.get_world().get_server().get_constants().get_poison().f().npc_data.get().get_or_default(&Some(attacker.get_id()), &Some(38)).unwrap());
        victim.start_poison_event();
    }
    pub fn should_execute(&self, attacker: &Mob, victim: &Mob) -> bool {
        if attacker.is_npc() && victim.is_player() {
            let player: Player = victim.cast::<Player>();
            if player.is_antidote_protected() {
                return false;
            }
            return (attacker.cast::<Npc>().get_def().get_name().to_lower_case().contains(&s("poison")) || attacker.cast::<Npc>().get_id() == NpcId::DUNGEON_SPIDER.id() || attacker.cast::<Npc>().get_id() == NpcId::TRIBESMAN.id() || attacker.cast::<Npc>().get_id() == NpcId::JUNGLE_SAVAGE.id()) && DataConversions::get_random().below(100) >= 90;
        }
        return false;
    }
    pub fn should_combat_stop(&self) -> bool {
        return false;
    }
}
