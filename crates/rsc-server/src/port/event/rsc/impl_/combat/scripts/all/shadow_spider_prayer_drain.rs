// Translated from com.openrsc.server.event.rsc.impl.combat.scripts.all.ShadowSpiderPrayerDrain by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub ShadowSpiderPrayerDrain(ShadowSpiderPrayerDrainFields): Obj, "com.openrsc.server.event.rsc.impl.combat.scripts.all.ShadowSpiderPrayerDrain" [OnCombatStartScript] {
    }
    methods {
        ON_COMBAT_START_SCRIPT_SHOULD_EXECUTE: fn(&Obj, &Mob, &Mob) -> bool = |this, attacker, defender| ShadowSpiderPrayerDrain::of(this).should_execute(attacker, defender);
        ON_COMBAT_START_SCRIPT_EXECUTE_SCRIPT: fn(&Obj, &Mob, &Mob) = |this, attacker, defender| ShadowSpiderPrayerDrain::of(this).execute_script(attacker, defender);
    }
}

impl ShadowSpiderPrayerDrain {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn should_execute(&self, attacker: &Mob, defender: &Mob) -> bool {
        return attacker.is_npc() && attacker.get_id() == NpcId::SHADOW_SPIDER.id() || defender.is_npc() && defender.get_id() == NpcId::SHADOW_SPIDER.id();
    }
    pub fn execute_script(&self, attacker: &Mob, defender: &Mob) {
        if attacker.is_npc() && defender.is_player() {
            defender.get_skills().set_level(Skill::PRAYER().get().id().unwrap(), Math::round((defender.get_skills().get_level(Skill::PRAYER().get().id().unwrap()) as f64) / 2.0) as i32);
            defender.cast::<Player>().player_server_message(MessageType::QUEST, &s("The spider drains your prayer"));
        } else if attacker.is_player() {
            attacker.get_skills().set_level(Skill::PRAYER().get().id().unwrap(), Math::round((attacker.get_skills().get_level(Skill::PRAYER().get().id().unwrap()) as f64) / 2.0) as i32);
            attacker.cast::<Player>().player_server_message(MessageType::QUEST, &s("The spider drains your prayer"));
        }
    }
}
