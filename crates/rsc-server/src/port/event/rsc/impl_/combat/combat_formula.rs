// Translated from com.openrsc.server.event.rsc.impl.combat.CombatFormula by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub CombatFormula(CombatFormulaFields): Obj, "com.openrsc.server.event.rsc.impl.combat.CombatFormula" [] {
    }
    methods {
    }
}

impl CombatFormula {
    pub fn calculate_melee_damage(source: &Mob) -> i32 {
        let max_roll: i32 = CombatFormula::get_melee_damage(source);
        let chosen_hit: i32 = if max_roll <= 0 { 0 } else { (DataConversions::get_random().below(max_roll) + 320) / 640 };
        return chosen_hit;
    }
    pub fn calculate_ranged_damage(source: &Mob, bow_id: i32, arrow_id: i32) -> i32 {
        let max_roll: i32 = CombatFormula::get_ranged_damage(source, bow_id, arrow_id);
        let chosen_hit: i32 = (DataConversions::get_random().below(max_roll) + 320) / 640;
        return chosen_hit;
    }
    pub fn calculate_magic_damage(spell_power: f64) -> i32 {
        return DataConversions::get_random().below((f64::floor(spell_power) as i32) + 1);
    }
    pub fn calculate_god_spell_damage(source: &Player) -> i32 {
        let god_capes: Array<i32> = arr!([ItemId::ZAMORAK_CAPE.id(), ItemId::SARADOMIN_CAPE.id(), ItemId::GUTHIX_CAPE.id()]);
        let mut has_cape_equipped: bool = false;
        for cape_id in god_capes.each() {
            if source.get_carried_items().get_equipment().has_equipped(cape_id) {
                has_cape_equipped = true;
                break;
            }
        }
        let has_charge_benefit: bool = source.is_charged() && has_cape_equipped;
        let god_spell_max: i32 = if has_charge_benefit { 25 } else { 18 };
        return CombatFormula::calculate_magic_damage(god_spell_max as f64);
    }
    pub fn calculate_iban_spell_damage() -> i32 {
        return CombatFormula::calculate_magic_damage(15.0);
    }
    pub fn calculate_accuracy(accuracy: f64, defence: f64) -> bool {
        let mut hit_chance: f64 = 0.0;
        if accuracy > defence {
            hit_chance = 1.0 - (defence + 2.0) / (2.0 * (accuracy + 1.0));
        } else {
            hit_chance = accuracy / (2.0 * (defence + 1.0));
        }
        let rand: f64 = Math::random();
        let did_hit: bool = rand <= hit_chance;
        return did_hit;
    }
    pub fn calculate_melee_accuracy(source: &Mob, victim: &Mob) -> bool {
        return CombatFormula::calculate_accuracy(CombatFormula::get_melee_accuracy(source), CombatFormula::get_melee_defence(victim));
    }
    pub fn calculate_ranged_accuracy(source: &Mob, bow_id: i32, victim: &Mob) -> bool {
        return CombatFormula::calculate_accuracy(CombatFormula::get_ranged_accuracy(source, bow_id), CombatFormula::get_melee_defence(victim));
    }
    pub fn do_melee_damage(source: &Mob, victim: &Mob) -> i32 {
        let mut is_hit: bool = CombatFormula::calculate_melee_accuracy(source, victim);
        let was_hit: bool = is_hit;
        let mut damage: i32 = CombatFormula::calculate_melee_damage(source);
        if victim.is::<Player>() {
            let player_victim: Player = victim.cast::<Player>();
            if is_hit {
                let damage_to_player: i32 = damage;
                let mut blocked_damage: i32 = 0;
                if SkillCapes::should_activate(&victim.cast::<Player>(), ItemId::DEFENSE_CAPE) && damage_to_player > 0 {
                    damage /= 2;
                    blocked_damage = damage;
                }
                player_victim.update_damage_and_blocked_damage_tracking(source, damage_to_player, blocked_damage);
            }
        }
        if source.is::<Player>() {
            while SkillCapes::should_activate_3(&source.cast::<Player>(), ItemId::ATTACK_CAPE, is_hit) {
                is_hit = CombatFormula::calculate_melee_accuracy(source, victim);
            }
            if !was_hit && is_hit {
                source.cast::<Player>().message(&s("@red@Your Attack cape has prevented a zero hit"));
            }
            let maximum: f64 = ((CombatFormula::get_melee_damage(source) + 320) as f64) / 640.0;
            if (damage as f64) >= maximum * 0.5 && SkillCapes::should_activate_3(&source.cast::<Player>(), ItemId::STRENGTH_CAPE, is_hit) {
                damage = ((damage as f64) + (maximum * 0.2)) as i32;
                source.cast::<Player>().message(&s("@ora@Your Strength cape has granted you a critical hit"));
            }
        }
        return if is_hit { damage } else { 0 };
    }
    pub fn do_ranged_damage(source: &Mob, bow_id: i32, arrow_id: i32, victim: &Mob, skill_cape: bool) -> i32 {
        let is_hit: bool = CombatFormula::calculate_ranged_accuracy(source, bow_id, victim);
        if !is_hit {
            return 0;
        }
        if skill_cape {
            let max_hit: i32 = (CombatFormula::get_ranged_damage(source, bow_id, arrow_id) + 320) / 640;
            return DataConversions::get_random().below(max_hit * 2);
        }
        return CombatFormula::calculate_ranged_damage(source, bow_id, arrow_id);
    }
    pub fn get_melee_damage(source: &Mob) -> i32 {
        let style_bonus: i32 = CombatFormula::style_bonus(source, 2);
        let prayer_bonus: f64 = CombatFormula::add_prayers(source, Prayers::BURST_OF_STRENGTH, Prayers::SUPERHUMAN_STRENGTH, Prayers::ULTIMATE_STRENGTH);
        let bonus_constant: i32 = if source.is_player() { 8 } else { 0 };
        let max_roll: f64 = (f64::floor((source.get_skills().get_level(Skill::STRENGTH().get().id().unwrap()) as f64) * prayer_bonus) + (bonus_constant as f64) + (style_bonus as f64)) * ((source.get_weapon_power_points() + 64) as f64);
        return max_roll as i32;
    }
    pub fn get_ranged_damage(source: &Mob, bow_id: i32, arrow_id: i32) -> i32 {
        let bonus_constant: i32 = if source.is_player() { 8 } else { 0 };
        let power: i32 = CombatFormula::ranged_power(arrow_id);
        let max_roll: f64 = ((source.get_skills().get_level(Skill::RANGED().get().id().unwrap()) + bonus_constant) * (power + 1 + 64)) as f64;
        return max_roll as i32;
    }
    pub fn get_melee_defence(defender: &Mob) -> f64 {
        let style_bonus: i32 = CombatFormula::style_bonus(defender, 1);
        let prayer_bonus: f64 = CombatFormula::add_prayers(defender, Prayers::THICK_SKIN, Prayers::ROCK_SKIN, Prayers::STEEL_SKIN);
        let bonus_constant: i32 = if defender.is_player() { 8 } else { 0 };
        let defense: f64 = (f64::floor((defender.get_skills().get_level(Skill::DEFENSE().get().id().unwrap()) as f64) * prayer_bonus) + (bonus_constant as f64) + (style_bonus as f64)) * ((defender.get_armour_points() + 64) as f64);
        return defense;
    }
    pub fn get_ranged_accuracy(attacker: &Mob, bow_id: i32) -> f64 {
        let bonus_constant: i32 = if attacker.is_player() { 8 } else { 0 };
        return ((attacker.get_skills().get_level(Skill::RANGED().get().id().unwrap()) + bonus_constant) * (CombatFormula::ranged_aim(bow_id) + 1 + 64)) as f64;
    }
    pub fn get_melee_accuracy(attacker: &Mob) -> f64 {
        let style_bonus: i32 = CombatFormula::style_bonus(attacker, 0);
        let prayer_bonus: f64 = CombatFormula::add_prayers(attacker, Prayers::CLARITY_OF_THOUGHT, Prayers::IMPROVED_REFLEXES, Prayers::INCREDIBLE_REFLEXES);
        let bonus_constant: i32 = if attacker.is_player() { 8 } else { 0 };
        let accuracy: f64 = (f64::floor((attacker.get_skills().get_level(Skill::ATTACK().get().id().unwrap()) as f64) * prayer_bonus) + (bonus_constant as f64) + (style_bonus as f64)) * ((attacker.get_weapon_aim_points() + 64) as f64);
        return accuracy;
    }
    pub fn style_bonus(attacker: &Mob, skill: i32) -> i32 {
        if attacker.is_npc() {
            return 0;
        }
        let style: i32 = attacker.get_combat_style();
        if style == ConstantsSkills::CONTROLLED_MODE {
            return 1;
        }
        return if skill == Skill::ATTACK().get().id().unwrap() && style == ConstantsSkills::ACCURATE_MODE || skill == Skill::DEFENSE().get().id().unwrap() && style == ConstantsSkills::DEFENSIVE_MODE || skill == Skill::STRENGTH().get().id().unwrap() && style == ConstantsSkills::AGGRESSIVE_MODE { 3 } else { 0 };
    }
    pub fn add_prayers(source: &Mob, prayer1: i32, prayer2: i32, prayer3: i32) -> f64 {
        if source.is_player() {
            let source_player: Player = source.cast::<Player>();
            if source_player.get_prayers().is_prayer_activated(prayer3) {
                return 1.15;
            }
            if source_player.get_prayers().is_prayer_activated(prayer2) {
                return 1.1;
            }
            if source_player.get_prayers().is_prayer_activated(prayer1) {
                return 1.05;
            }
        }
        return 1.0;
    }
    pub fn ranged_power(arrow_id: i32) -> i32 {
        match ItemId::get_by_id(Some(arrow_id)).checked() {
            ItemId::BRONZE_THROWING_DART | ItemId::POISONED_BRONZE_THROWING_DART | ItemId::BRONZE_ARROWS | ItemId::POISON_BRONZE_ARROWS => {
                return 15;
            }
            ItemId::IRON_THROWING_DART | ItemId::POISONED_IRON_THROWING_DART => {
                return 17;
            }
            ItemId::IRON_ARROWS | ItemId::POISON_IRON_ARROWS | ItemId::CROSSBOW_BOLTS | ItemId::POISON_CROSSBOW_BOLTS => {
                return 20;
            }
            ItemId::STEEL_THROWING_DART | ItemId::POISONED_STEEL_THROWING_DART => {
                return 22;
            }
            ItemId::STEEL_ARROWS | ItemId::POISON_STEEL_ARROWS | ItemId::MITHRIL_THROWING_DART | ItemId::POISONED_MITHRIL_THROWING_DART | ItemId::BRONZE_THROWING_KNIFE | ItemId::POISONED_BRONZE_THROWING_KNIFE => {
                return 25;
            }
            ItemId::ADAMANTITE_THROWING_DART | ItemId::POISONED_ADAMANTITE_THROWING_DART => {
                return 27;
            }
            ItemId::RUNE_THROWING_DART | ItemId::POISONED_RUNE_THROWING_DART | ItemId::MITHRIL_ARROWS | ItemId::POISON_MITHRIL_ARROWS | ItemId::OYSTER_PEARL_BOLTS | ItemId::IRON_THROWING_KNIFE | ItemId::POISONED_IRON_THROWING_KNIFE => {
                return 30;
            }
            ItemId::ADAMANTITE_ARROWS | ItemId::POISON_ADAMANTITE_ARROWS | ItemId::STEEL_THROWING_KNIFE | ItemId::POISONED_STEEL_THROWING_KNIFE | ItemId::BLACK_THROWING_KNIFE | ItemId::POISONED_BLACK_THROWING_KNIFE => {
                return 35;
            }
            ItemId::RUNE_ARROWS | ItemId::POISON_RUNE_ARROWS | ItemId::MITHRIL_THROWING_KNIFE | ItemId::POISONED_MITHRIL_THROWING_KNIFE => {
                return 40;
            }
            ItemId::ADAMANTITE_THROWING_KNIFE | ItemId::POISONED_ADAMANTITE_THROWING_KNIFE => {
                return 45;
            }
            ItemId::RUNE_THROWING_KNIFE | ItemId::POISONED_RUNE_THROWING_KNIFE | ItemId::DRAGON_ARROWS | ItemId::POISON_DRAGON_ARROWS | ItemId::DRAGON_BOLTS | ItemId::POISON_DRAGON_BOLTS => {
                return 50;
            }
            ItemId::BRONZE_SPEAR | ItemId::POISONED_BRONZE_SPEAR => {
                return 29;
            }
            ItemId::IRON_SPEAR | ItemId::POISONED_IRON_SPEAR => {
                return 37;
            }
            ItemId::STEEL_SPEAR | ItemId::POISONED_STEEL_SPEAR => {
                return 46;
            }
            ItemId::MITHRIL_SPEAR | ItemId::POISONED_MITHRIL_SPEAR => {
                return 53;
            }
            ItemId::ADAMANTITE_SPEAR | ItemId::POISONED_ADAMANTITE_SPEAR => {
                return 61;
            }
            ItemId::RUNE_SPEAR | ItemId::POISONED_RUNE_SPEAR => {
                return 69;
            }
            _ => {
                return 0;
            }
        }
        unreachable!()
    }
    pub fn ranged_aim(bow_id: i32) -> i32 {
        match ItemId::get_by_id(Some(bow_id)).checked() {
            ItemId::SHORTBOW => {
                return 10;
            }
            ItemId::CROSSBOW | ItemId::PHOENIX_CROSSBOW => {
                return 12;
            }
            ItemId::LONGBOW | ItemId::OAK_SHORTBOW => {
                return 15;
            }
            ItemId::WILLOW_SHORTBOW | ItemId::OAK_LONGBOW => {
                return 20;
            }
            ItemId::BRONZE_THROWING_DART | ItemId::POISONED_BRONZE_THROWING_DART | ItemId::MAPLE_SHORTBOW | ItemId::WILLOW_LONGBOW => {
                return 25;
            }
            ItemId::IRON_THROWING_DART | ItemId::POISONED_IRON_THROWING_DART | ItemId::BRONZE_THROWING_KNIFE | ItemId::POISONED_BRONZE_THROWING_KNIFE | ItemId::YEW_SHORTBOW | ItemId::MAPLE_LONGBOW => {
                return 30;
            }
            ItemId::STEEL_THROWING_DART | ItemId::POISONED_STEEL_THROWING_DART | ItemId::IRON_THROWING_KNIFE | ItemId::POISONED_IRON_THROWING_KNIFE | ItemId::MAGIC_SHORTBOW | ItemId::YEW_LONGBOW => {
                return 35;
            }
            ItemId::MITHRIL_THROWING_DART | ItemId::POISONED_MITHRIL_THROWING_DART | ItemId::BLACK_THROWING_KNIFE | ItemId::POISONED_BLACK_THROWING_KNIFE | ItemId::STEEL_THROWING_KNIFE | ItemId::POISONED_STEEL_THROWING_KNIFE | ItemId::MAGIC_LONGBOW | ItemId::DRAGON_CROSSBOW => {
                return 40;
            }
            ItemId::ADAMANTITE_THROWING_DART | ItemId::POISONED_ADAMANTITE_THROWING_DART | ItemId::MITHRIL_THROWING_KNIFE | ItemId::POISONED_MITHRIL_THROWING_KNIFE => {
                return 45;
            }
            ItemId::RUNE_THROWING_DART | ItemId::POISONED_RUNE_THROWING_DART | ItemId::ADAMANTITE_THROWING_KNIFE | ItemId::POISONED_ADAMANTITE_THROWING_KNIFE => {
                return 50;
            }
            ItemId::RUNE_THROWING_KNIFE | ItemId::POISONED_RUNE_THROWING_KNIFE => {
                return 55;
            }
            ItemId::BRONZE_SPEAR | ItemId::POISONED_BRONZE_SPEAR => {
                return 25;
            }
            ItemId::IRON_SPEAR | ItemId::POISONED_IRON_SPEAR => {
                return 33;
            }
            ItemId::STEEL_SPEAR | ItemId::POISONED_STEEL_SPEAR => {
                return 41;
            }
            ItemId::MITHRIL_SPEAR | ItemId::POISONED_MITHRIL_SPEAR => {
                return 49;
            }
            ItemId::ADAMANTITE_SPEAR | ItemId::POISONED_ADAMANTITE_SPEAR => {
                return 57;
            }
            ItemId::RUNE_SPEAR | ItemId::POISONED_RUNE_SPEAR => {
                return 65;
            }
            _ => {
                return 0;
            }
        }
        unreachable!()
    }
}
