// Translated from com.openrsc.server.event.rsc.impl.combat.scripts.all.SilverlightEffect by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub SilverlightEffect(SilverlightEffectFields): Obj, "com.openrsc.server.event.rsc.impl.combat.scripts.all.SilverlightEffect" [OnCombatStartScript] {
    }
    methods {
        ON_COMBAT_START_SCRIPT_SHOULD_EXECUTE: fn(&Obj, &Mob, &Mob) -> bool = |this, attacker, victim| SilverlightEffect::of(this).should_execute(attacker, victim);
        ON_COMBAT_START_SCRIPT_EXECUTE_SCRIPT: fn(&Obj, &Mob, &Mob) = |this, attacker, defender| SilverlightEffect::of(this).execute_script(attacker, defender);
    }
}

impl SilverlightEffect {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn should_execute(&self, attacker: &Mob, victim: &Mob) -> bool {
        let other_demon_i_ds: Array<i32> = arr!([NpcId::DELRITH.id(), NpcId::OTHAINIAN.id(), NpcId::DOOMION.id(), NpcId::HOLTHION.id(), NpcId::NEZIKCHENED.id()]);
        if attacker.is_player() && victim.is_npc() {
            let attacker_player: Player = attacker.cast::<Player>();
            let npc_victim: Npc = victim.cast::<Npc>();
            if (npc_victim.get_def().get_name().to_lower_case().contains(&s("demon")) || DataConversions::in_array(&other_demon_i_ds, npc_victim.get_id())) && attacker_player.get_carried_items().get_equipment().has_equipped(ItemId::SILVERLIGHT.id()) {
                return true;
            }
        }
        if victim.is_player() && attacker.is_npc() {
            let attacker_npc: Npc = attacker.cast::<Npc>();
            let player_victim: Player = victim.cast::<Player>();
            return (attacker_npc.get_def().get_name().to_lower_case().contains(&s("demon")) || DataConversions::in_array(&other_demon_i_ds, attacker_npc.get_id())) && player_victim.get_carried_items().get_equipment().has_equipped(ItemId::SILVERLIGHT.id());
        }
        return false;
    }
    pub fn execute_script(&self, attacker: &Mob, defender: &Mob) {
        let player: Player = if attacker.is_player() { attacker.cast::<Player>() } else { defender.cast::<Player>() };
        let npc: Npc = if defender.is_npc() { defender.cast::<Npc>() } else { attacker.cast::<Npc>() };
        for i in 0..3 {
            let max_stat: i32 = npc.get_skills().get_max_stat(i);
            let new_stat: i32 = max_stat - (((max_stat as f64) * 0.15) as i32);
            npc.get_skills().set_level(i, new_stat);
        }
        player.message(&s("As you strike the demon with silverlight he appears to weaken a lot"));
    }
}
