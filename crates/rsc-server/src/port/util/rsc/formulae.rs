// Translated from com.openrsc.server.util.rsc.Formulae by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Formulae(FormulaeFields): Obj, "com.openrsc.server.util.rsc.Formulae" [] {
    }
    methods {
    }
}

impl Formulae {
    #[allow(non_snake_case)]
    pub fn arrowIDs() -> &'static Field<Array<i32>> {
        static_field!(Array<i32> = arr!([ItemId::POISON_DRAGON_ARROWS.id(), ItemId::DRAGON_ARROWS.id(), ItemId::ICE_ARROWS.id(), ItemId::POISON_RUNE_ARROWS.id(), ItemId::RUNE_ARROWS.id(), ItemId::POISON_ADAMANTITE_ARROWS.id(), ItemId::ADAMANTITE_ARROWS.id(), ItemId::POISON_MITHRIL_ARROWS.id(), ItemId::MITHRIL_ARROWS.id(), ItemId::POISON_STEEL_ARROWS.id(), ItemId::STEEL_ARROWS.id(), ItemId::POISON_IRON_ARROWS.id(), ItemId::IRON_ARROWS.id(), ItemId::POISON_BRONZE_ARROWS.id(), ItemId::BRONZE_ARROWS.id()]))
    }
    #[allow(non_snake_case)]
    pub fn boltIDs() -> &'static Field<Array<i32>> {
        static_field!(Array<i32> = arr!([ItemId::OYSTER_PEARL_BOLTS.id(), ItemId::POISON_CROSSBOW_BOLTS.id(), ItemId::CROSSBOW_BOLTS.id(), ItemId::DRAGON_BOLTS.id(), ItemId::POISON_DRAGON_BOLTS.id()]))
    }
    #[allow(non_snake_case)]
    pub fn miningAxeIDs() -> &'static Field<Array<i32>> {
        static_field!(Array<i32> = arr!([ItemId::RUNE_PICKAXE.id(), ItemId::ADAMANTITE_PICKAXE.id(), ItemId::MITHRIL_PICKAXE.id(), ItemId::STEEL_PICKAXE.id(), ItemId::IRON_PICKAXE.id(), ItemId::BRONZE_PICKAXE.id()]))
    }
    #[allow(non_snake_case)]
    pub fn miningAxeLvls() -> &'static Field<Array<i32>> {
        static_field!(Array<i32> = arr!([41, 31, 21, 6, 1, 1]))
    }
    #[allow(non_snake_case)]
    pub fn gemDropIDs() -> &'static Field<Array<i32>> {
        static_field!(Array<i32> = arr!([ItemId::NOTHING.id(), ItemId::UNCUT_SAPPHIRE.id(), ItemId::UNCUT_EMERALD.id(), ItemId::UNCUT_RUBY.id(), ItemId::UNCUT_DIAMOND.id(), ItemId::LOOP_KEY_HALF.id(), ItemId::TOOTH_KEY_HALF.id(), ItemId::NOTHING_REROLL.id()]))
    }
    #[allow(non_snake_case)]
    pub fn gemDropWeights() -> &'static Field<Array<i32>> {
        static_field!(Array<i32> = arr!([63, 32, 16, 8, 4, 2, 2, 1]))
    }
    #[allow(non_snake_case)]
    pub fn rareDropIDs() -> &'static Field<Array<i32>> {
        static_field!(Array<i32> = arr!([ItemId::NOTHING.id(), ItemId::LEFT_HALF_DRAGON_SQUARE_SHIELD.id()]))
    }
    #[allow(non_snake_case)]
    pub fn rareDropWeights() -> &'static Field<Array<i32>> {
        static_field!(Array<i32> = arr!([124, 4]))
    }
    #[allow(non_snake_case)]
    pub fn throwingIDs() -> &'static Field<Array<i32>> {
        static_field!(Array<i32> = arr!([ItemId::IRON_THROWING_KNIFE.id(), ItemId::BRONZE_THROWING_KNIFE.id(), ItemId::STEEL_THROWING_KNIFE.id(), ItemId::MITHRIL_THROWING_KNIFE.id(), ItemId::ADAMANTITE_THROWING_KNIFE.id(), ItemId::RUNE_THROWING_KNIFE.id(), ItemId::BLACK_THROWING_KNIFE.id(), ItemId::BRONZE_THROWING_DART.id(), ItemId::IRON_THROWING_DART.id(), ItemId::POISONED_BRONZE_THROWING_DART.id(), ItemId::POISONED_IRON_THROWING_DART.id(), ItemId::POISONED_STEEL_THROWING_DART.id(), ItemId::POISONED_MITHRIL_THROWING_DART.id(), ItemId::POISONED_ADAMANTITE_THROWING_DART.id(), ItemId::POISONED_RUNE_THROWING_DART.id(), ItemId::POISONED_BRONZE_THROWING_KNIFE.id(), ItemId::POISONED_IRON_THROWING_KNIFE.id(), ItemId::POISONED_STEEL_THROWING_KNIFE.id(), ItemId::POISONED_MITHRIL_THROWING_KNIFE.id(), ItemId::POISONED_BLACK_THROWING_KNIFE.id(), ItemId::POISONED_ADAMANTITE_THROWING_KNIFE.id(), ItemId::POISONED_RUNE_THROWING_KNIFE.id(), ItemId::RUNE_THROWING_DART.id(), ItemId::ADAMANTITE_THROWING_DART.id(), ItemId::MITHRIL_THROWING_DART.id(), ItemId::STEEL_THROWING_DART.id(), ItemId::BRONZE_SPEAR.id(), ItemId::IRON_SPEAR.id(), ItemId::STEEL_SPEAR.id(), ItemId::MITHRIL_SPEAR.id(), ItemId::ADAMANTITE_SPEAR.id(), ItemId::RUNE_SPEAR.id(), ItemId::POISONED_BRONZE_SPEAR.id(), ItemId::POISONED_IRON_SPEAR.id(), ItemId::POISONED_STEEL_SPEAR.id(), ItemId::POISONED_MITHRIL_SPEAR.id(), ItemId::POISONED_ADAMANTITE_SPEAR.id(), ItemId::POISONED_RUNE_SPEAR.id()]))
    }
    #[allow(non_snake_case)]
    pub fn fishingToolIDs() -> &'static Field<Array<i32>> {
        static_field!(Array<i32> = arr!([ItemId::OILY_FISHING_ROD.id(), ItemId::LOBSTER_POT.id(), ItemId::HARPOON.id(), ItemId::FLY_FISHING_ROD.id(), ItemId::BIG_NET.id(), ItemId::FISHING_ROD.id(), ItemId::NET.id()]))
    }
    #[allow(non_snake_case)]
    pub fn unidentifiedHerbs() -> &'static Field<Array<i32>> {
        static_field!(Array<i32> = arr!([ItemId::UNIDENTIFIED_GUAM_LEAF.id(), ItemId::UNIDENTIFIED_MARRENTILL.id(), ItemId::UNIDENTIFIED_TARROMIN.id(), ItemId::UNIDENTIFIED_HARRALANDER.id(), ItemId::UNIDENTIFIED_RANARR_WEED.id(), ItemId::UNIDENTIFIED_IRIT_LEAF.id(), ItemId::UNIDENTIFIED_AVANTOE.id(), ItemId::UNIDENTIFIED_KWUARM.id(), ItemId::UNIDENTIFIED_CADANTINE.id(), ItemId::UNIDENTIFIED_DWARF_WEED.id(), ItemId::UNIDENTIFIED_TORSTOL.id(), ItemId::UNIDENTIFIED_SNAKE_WEED.id(), ItemId::UNIDENTIFIED_ARDRIGAL.id(), ItemId::UNIDENTIFIED_SITO_FOIL.id(), ItemId::UNIDENTIFIED_VOLENCIA_MOSS.id(), ItemId::UNIDENTIFIED_ROGUES_PURSE.id()]))
    }
    #[allow(non_snake_case)]
    pub fn F2PWILD_LOCS() -> &'static Field<Array<Array<AwtPoint>>> {
        static_field!(Array<Array<AwtPoint>> = arr!([arr!([AwtPoint::new_int_int(48, 96), AwtPoint::new_int_int(335, 142)]), arr!([AwtPoint::new_int_int(144, 190), AwtPoint::new_int_int(576, 622)])]))
    }
    #[allow(non_snake_case)]
    pub fn P2P_LOCS() -> &'static Field<Array<Array<AwtPoint>>> {
        static_field!(Array<Array<AwtPoint>> = arr!([arr!([AwtPoint::new_int_int(436, 432), AwtPoint::new_int_int(719, 906)]), arr!([AwtPoint::new_int_int(48, 96), AwtPoint::new_int_int(335, 142)]), arr!([AwtPoint::new_int_int(343, 567), AwtPoint::new_int_int(457, 432)]), arr!([AwtPoint::new_int_int(203, 3206), AwtPoint::new_int_int(233, 3265)]), arr!([AwtPoint::new_int_int(397, 525), AwtPoint::new_int_int(441, 579)]), arr!([AwtPoint::new_int_int(431, 0), AwtPoint::new_int_int(1007, 1007)]), arr!([AwtPoint::new_int_int(335, 734), AwtPoint::new_int_int(437, 894)])]))
    }
    #[allow(non_snake_case)]
    pub fn woodcuttingAxeIDs() -> &'static Field<Array<i32>> {
        static_field!(Array<i32> = arr!([ItemId::DRAGON_WOODCUTTING_AXE.id(), ItemId::RUNE_AXE.id(), ItemId::ADAMANTITE_AXE.id(), ItemId::MITHRIL_AXE.id(), ItemId::BLACK_AXE.id(), ItemId::STEEL_AXE.id(), ItemId::IRON_AXE.id(), ItemId::BRONZE_AXE.id()]))
    }
    pub fn get_direction(you: &Mob, x: i32, y: i32) -> i32 {
        let delta_x: i32 = you.get_x() - x;
        let delta_y: i32 = you.get_y() - y;
        if delta_x < 0 {
            if delta_y > 0 {
                return 1;
            }
            if delta_y == 0 {
                return 2;
            }
            return 3;
        }
        if delta_x > 0 {
            if delta_y < 0 {
                return 5;
            }
            if delta_y == 0 {
                return 6;
            }
            return 7;
        }
        if delta_y > 0 {
            return 0;
        }
        if delta_y < 0 {
            return 4;
        }
        return -1;
    }
    pub fn burn_food(player: &Player, food_id: i32, cooking_level: i32) -> bool {
        let gauntlet_bonus: bool = player.get_carried_items().get_equipment().has_equipped(ItemId::GAUNTLETS_OF_COOKING.id()) && player.get_cache().get_int(&s("famcrest_gauntlets")) == Gauntlets::COOKING.id();
        let bonus_level: i32 = if gauntlet_bonus { if food_id == ItemId::RAW_SWORDFISH.id() { 6 } else { if food_id == ItemId::RAW_LOBSTER.id() || food_id == ItemId::RAW_SHARK.id() { 11 } else { 0 } } } else { 0 };
        let effective_level: i32 = cooking_level + bonus_level;
        let level_req: i32 = player.get_world().get_server().get_entity_handler().get_item_cooking_def(food_id).get_req_level();
        let level_stop_fail: i32 = if !player.get_world().get_server().get_entity_handler().get_item_perfect_cooking_def(food_id).is_null() { player.get_world().get_server().get_entity_handler().get_item_perfect_cooking_def(food_id).get_req_level() } else { level_req + 35 };
        return !Formulae::calc_production_successful_legacy(level_req, effective_level, true, level_stop_fail);
    }
    pub fn good_wine(cooking_level: i32) -> bool {
        return Formulae::calc_production_successful_legacy(35, cooking_level, true, 70);
    }
    pub fn cast_spell(def: &SpellDef, magic_level: i32, magic_equip: i32) -> bool {
        let level_diff: i32 = magic_level - def.get_req_level();
        if magic_equip >= 30 && level_diff >= 5 {
            return true;
        }
        if magic_equip >= 25 && level_diff >= 6 {
            return true;
        }
        if magic_equip >= 20 && level_diff >= 7 {
            return true;
        }
        if magic_equip >= 15 && level_diff >= 8 {
            return true;
        }
        if magic_equip >= 10 && level_diff >= 9 {
            return true;
        }
        if level_diff < 0 {
            return false;
        }
        if level_diff >= 10 {
            return true;
        }
        return DataConversions::random(0, (level_diff + 2) * 2) != 0;
    }
    pub fn combat_experience(mob: &Mob) -> i32 {
        if mob.is_npc() {
            return mob.get_combat_level_1(true) * 2 + 20;
        } else {
            return mob.get_combat_level_1(false) + 10;
        }
        unreachable!()
    }
    pub fn ranged_hit_experience(mob: &Mob, damage_made: i32) -> i32 {
        if mob.is_npc() {
            return 0;
        } else {
            let constrained_dmg: i32 = i32::min(mob.get_skills().get_level(Skill::HITS().get().id().unwrap()), damage_made);
            let total_xp: i32 = 16 * constrained_dmg;
            let base_xp: i32 = total_xp / 3;
            let remainder: i32 = total_xp % 12;
            let mut send_xp: i32 = 0;
            if remainder == 0 {
                send_xp = base_xp;
            } else if remainder <= 6 {
                send_xp = base_xp + (if DataConversions::random(0, 2) == 0 { 1 } else { 0 });
            } else {
                send_xp = base_xp + (if DataConversions::random(0, 2) == 0 { 0 } else { 1 });
            }
            return send_xp;
        }
        unreachable!()
    }
    pub fn crack_pot(required_lvl: i32, crafting_lvl: i32) -> bool {
        let level_stop_fail: i32 = required_lvl + 8;
        return !Formulae::calc_production_successful_legacy(required_lvl, crafting_lvl, true, level_stop_fail);
    }
    pub fn break_golden_item(required_lvl: i32, smithing_lvl: i32) -> bool {
        let level_stop_fail: i32 = required_lvl + 30;
        return !Formulae::calc_production_successful_legacy(required_lvl, smithing_lvl, true, level_stop_fail);
    }
    pub fn smash_gem(gem_id: i32, required_lvl: i32, crafting_lvl: i32) -> bool {
        let semiprecious: Array<i32> = arr!([ItemId::UNCUT_OPAL.id(), ItemId::UNCUT_JADE.id(), ItemId::UNCUT_RED_TOPAZ.id()]);
        if !DataConversions::in_array(&semiprecious, gem_id) {
            return false;
        }
        let level_stop_fail: i32 = required_lvl + 89;
        return !Formulae::calc_production_successful_legacy(required_lvl, crafting_lvl, true, level_stop_fail);
    }
    pub fn cut_web() -> bool {
        return DataConversions::random(0, 4) <= 1;
    }
    pub fn fail_calculation(player: &Player, skill: i32, req_level: i32) -> bool {
        let level_diff: i32 = player.get_skills().get_level(skill) - req_level;
        if level_diff < 0 {
            return false;
        }
        if level_diff >= 20 {
            return true;
        }
        return DataConversions::random(0, level_diff + 1) != 0;
    }
    pub fn calc_gathering_successful_legacy(level_req: i32, skill_level: i32) -> bool {
        return Formulae::calc_gathering_successful_legacy_3(level_req, skill_level, 0);
    }
    pub fn calc_gathering_successful_legacy_3(level_req: i32, skill_level: i32, equipment_bonus: i32) -> bool {
        let roll: i32 = DataConversions::random(1, 128);
        if skill_level < level_req {
            return false;
        }
        let threshold: i32 = i32::min(127, i32::max(1, skill_level + equipment_bonus + 40 - (((level_req as f64) * 1.5) as i32)));
        return roll <= threshold;
    }
    pub fn calc_production_successful_legacy(level_req: i32, skill_level: i32, stops_failing: bool, level_stop_fail: i32) -> bool {
        return Formulae::calc_production_successful_legacy_5(level_req, skill_level, stops_failing, level_stop_fail, 1);
    }
    pub fn calc_production_successful_legacy_5(level_req: i32, skill_level: i32, stops_failing: bool, level_stop_fail: i32, min_fail_chance: i32) -> bool {
        let roll: i32 = DataConversions::random(1, 256);
        if skill_level < level_req {
            return false;
        }
        let max_threshold: i32 = if stops_failing { 256 } else { 256 - min_fail_chance };
        let threshold: i32 = i32::min(max_threshold, f64::floor(64.0 + ((skill_level - 1) as f64) * (19200.0 / ((level_stop_fail * 98) as f64))) as i32);
        return roll <= threshold;
    }
    pub fn interp(low: f64, high: f64, level: i32) -> f64 {
        let value: i32 = (f64::floor(low * ((99 - level) as f64) / 98.0) + f64::floor(high * ((level - 1) as f64) / 98.0) + 1.0) as i32;
        return f64::min(f64::max((value as f64) / 256.0, 0.0), 1.0);
    }
    pub fn cascade_interp(bounds: &Array<SkillSuccessRate>, level: i32, index: i32) -> f64 {
        let mut rate: f64 = 1.0;
        {
            let mut bounds_index: i32 = 0;
            while bounds_index < bounds.len() {
                if bounds_index == index {
                    rate = rate * Formulae::interp(bounds.at(bounds_index).f().low_rate.get() as f64, bounds.at(bounds_index).f().high_rate.get() as f64, level);
                    return rate;
                }
                if level >= bounds.at(bounds_index).f().required_level.get() {
                    rate = rate * (1.0 - Formulae::interp(bounds.at(bounds_index).f().low_rate.get() as f64, bounds.at(bounds_index).f().high_rate.get() as f64, level));
                }
                bounds_index += 1;
            }
        }
        return 0.0;
    }
    pub fn get_combatlevel(mob: &Mob, stats: &Array<i32>, is_special: bool) -> i32 {
        let account_ranged: i32 = 7 & 1;
        let account_magic: i32 = (7 & 2) >> 1;
        let account_prayer: i32 = (7 & 4) >> 2;
        return Formulae::get_combat_level(stats.at(Skill::ATTACK().get().id().unwrap()), stats.at(Skill::DEFENSE().get().id().unwrap()), stats.at(Skill::STRENGTH().get().id().unwrap()), stats.at(Skill::HITS().get().id().unwrap()), stats.at(Skill::MAGIC().get().id().unwrap()) * account_magic, stats.at(Skill::PRAYER().get().id().unwrap()) * account_prayer, stats.at(Skill::RANGED().get().id().unwrap()) * account_ranged, false, is_special);
        unreachable!()
    }
    pub fn get_combat_level(att: i32, def: i32, str: i32, hits: i32, magic: i32, pray: i32, range: i32, is_combined: bool, is_special: bool) -> i32 {
        let multiplier: i32 = if is_special { 2 } else { 1 };
        let divider: i32 = if is_combined { 2 } else { 1 };
        let attack: f64 = (multiplier * (att + str)) as f64;
        let defense: f64 = (multiplier * def + hits) as f64;
        let mut mage: f64 = (pray + magic) as f64;
        mage /= 8.0 * (divider as f64);
        let ranged: f64 = (multiplier * range) as f64;
        let mut level: f64 = 0.0;
        if attack < ranged * 1.5 {
            level = (if is_special { (2.0 * defense + 3.0 * ranged) / 14.0 } else { (2.0 * defense + 3.0 * ranged) / 8.0 }) + mage;
        } else {
            level = (if is_special { (attack + defense) / 7.0 } else { (attack + defense) / 4.0 }) + mage;
        }
        return f64::floor(level) as i32;
    }
    pub fn get_empty_jug(full_jug: i32) -> i32 {
        match ItemId::get_by_id(Some(full_jug)).checked() {
            ItemId::BUCKET_OF_WATER => {
                return ItemId::BUCKET.id();
            }
            ItemId::JUG_OF_WATER => {
                return ItemId::JUG.id();
            }
            ItemId::BOWL_OF_WATER => {
                return ItemId::BOWL.id();
            }
            _ => {
                return ItemId::NOTHING.id();
            }
        }
        unreachable!()
    }
    pub fn cut_cacti() -> bool {
        return DataConversions::random(0, 100) > 75;
    }
    pub fn get_height(y: i32) -> i32 {
        return y / 944;
    }
    pub fn get_height_point(location: &Point) -> i32 {
        return Formulae::get_height(location.get_y());
    }
    pub fn get_lvl_diff_colour(lvl_diff: i32) -> Str {
        if lvl_diff < -9 {
            return s("@red@");
        } else if lvl_diff < -6 {
            return s("@or3@");
        } else if lvl_diff < -3 {
            return s("@or2@");
        } else if lvl_diff < 0 {
            return s("@or1@");
        } else if lvl_diff > 9 {
            return s("@gre@");
        } else if lvl_diff > 6 {
            return s("@gr3@");
        } else if lvl_diff > 3 {
            return s("@gr2@");
        } else if lvl_diff > 0 {
            return s("@gr1@");
        }
        return s("@whi@");
    }
    pub fn get_new_y(current_y: i32, up: bool) -> i32 {
        let height: i32 = Formulae::get_height(current_y);
        let mut new_height: i32 = 0;
        if up {
            if height == 3 {
                new_height = 0;
            } else if height >= 2 {
                return current_y;
            } else {
                new_height = height + 1;
            }
        } else {
            if height == 0 {
                new_height = 3;
            } else if height >= 3 {
                return current_y;
            } else {
                new_height = height - 1;
            }
        }
        return new_height * 944 + current_y % 944;
    }
    pub fn is_p2_p(f2pwildy: bool, objs: &Array<Object>) -> bool {
        let mut x: i32 = -1;
        let mut y: i32 = -1;
        if objs.len() == 1 {
            let obj: Object = objs.at(0);
            if obj.is::<GameObjectLoc>() {
                x = obj.cast::<GameObjectLoc>().get_x();
                y = obj.cast::<GameObjectLoc>().get_y();
            } else if obj.is::<ItemLoc>() {
                x = obj.cast::<ItemLoc>().f().x.get();
                y = obj.cast::<ItemLoc>().f().y.get();
            } else if obj.is::<NPCLoc>() {
                x = obj.cast::<NPCLoc>().f().start_x.get();
                y = obj.cast::<NPCLoc>().f().start_y.get();
            }
        } else {
            if objs.at(0).is::<Option<i32>>() && objs.at(1).is::<Option<i32>>() {
                x = objs.at(0).cast::<Option<i32>>().unwrap();
                y = objs.at(1).cast::<Option<i32>>().unwrap();
            }
        }
        if x == -1 {
            return false;
        }
        if !f2pwildy {
            for p2p_loc in Formulae::P2P_LOCS().get().each() {
                for ele in 0..4 {
                    if (x as f64) >= p2p_loc.at(0).get_x() && (x as f64) <= p2p_loc.at(1).get_x() && (y as f64) >= p2p_loc.at(0).get_y() + ((ele * 944) as f64) && (y as f64) <= p2p_loc.at(1).get_y() + ((ele * 944) as f64) {
                        return true;
                    }
                }
            }
        } else {
            for f2pwild_loc in Formulae::F2PWILD_LOCS().get().each() {
                for ele in 0..4 {
                    if (x as f64) >= f2pwild_loc.at(0).get_x() && (x as f64) <= f2pwild_loc.at(1).get_x() && (y as f64) >= f2pwild_loc.at(0).get_y() + ((ele * 944) as f64) && (y as f64) <= f2pwild_loc.at(1).get_y() + ((ele * 944) as f64) {
                        return true;
                    }
                }
            }
        }
        return false;
    }
    pub fn is_general_meat(item: &Item) -> bool {
        return DataConversions::in_array(&arr!([ItemId::COOKEDMEAT.id(), ItemId::RAW_CHICKEN.id(), ItemId::RAW_BEAR_MEAT.id(), ItemId::RAW_RAT_MEAT.id(), ItemId::RAW_BEEF.id()]), item.get_catalog_id());
    }
    pub fn light_logs(firemaking_lvl: i32) -> bool {
        return Formulae::calc_production_successful_legacy(1, firemaking_lvl, true, 60);
    }
    pub fn light_custom_logs(def: &FiremakingDef, firemaking_lvl: i32) -> bool {
        let level_req: i32 = def.get_required_level();
        let level_stop_fail: i32 = level_req + 59;
        return Formulae::calc_production_successful_legacy(level_req, firemaking_lvl, true, level_stop_fail);
    }
    pub fn chop_logs(woodcutting_lvl: i32) -> bool {
        return Formulae::calc_production_successful_legacy(1, woodcutting_lvl, true, 60);
    }
    pub fn get_levels_to_reduce_attack_kbd(player: &Player) -> i32 {
        let mut levels: i32 = 0;
        let curr_lvl: i32 = Functions::get_current_level(player, Skill::RANGED().get().id().unwrap());
        let max_lvl: i32 = Functions::get_max_level(player, Skill::RANGED().get().id().unwrap());
        let ratio: i32 = curr_lvl * 100 / max_lvl;
        if curr_lvl <= 3 {
            return 0;
        }
        if ratio >= 81 {
            levels = ((max_lvl as f64) * 0.3) as i32;
        } else if ratio >= 61 {
            levels = ((max_lvl as f64) * 0.2) as i32;
        } else if ratio >= 41 {
            levels = ((max_lvl as f64) * 0.15) as i32;
        } else if ratio >= 31 {
            levels = ((max_lvl as f64) * 0.1) as i32;
        } else if ratio >= 21 {
            levels = ((max_lvl as f64) * 0.075) as i32;
        } else if ratio >= 16 {
            levels = ((max_lvl as f64) * 0.05) as i32;
        } else if ratio >= 11 {
            levels = ((max_lvl as f64) * 0.025) as i32;
        } else {
            levels = 1;
        }
        return levels;
    }
    pub fn lose_arrow(damage: i32) -> bool {
        return DataConversions::random(0, 6) != 0;
    }
    pub fn weighted_random_choice(list: &Array<i32>, weights: &Array<i32>) -> i32 {
        return Formulae::weighted_random_choice_3(list, weights, 0);
    }
    pub fn weighted_random_choice_3(list: &Array<i32>, weights: &Array<i32>, default_return: i32) -> i32 {
        if list.len() != weights.len() {
            throw(Throwable::new("InvalidParameterException", &s("weightedRandomChoice ID list and weights must be of equal length").obj().text()));
        }
        let mut total: i32 = 0;
        for x in weights.each() {
            total += x;
        }
        let r: i32 = DataConversions::random(0, total - 1);
        total = 0;
        {
            let mut i: i32 = 0;
            while i < list.len() {
                if r >= total && r < total + weights.at(i) {
                    return list.at(i);
                }
                total += weights.at(i);
                i += 1;
            }
        }
        return default_return;
    }
    pub fn get_splendor_boost(amount: i32) -> i32 {
        let boost: i32 = amount * 9;
        return i32::min(boost, 1000);
    }
    pub fn calculate_gem_drop(player: &Player) -> i32 {
        let roll1: i32 = Formulae::weighted_random_choice_3(&Formulae::gemDropIDs().get(), &Formulae::gemDropWeights().get(), ItemId::NOTHING.id());
        if roll1 != ItemId::NOTHING_REROLL.id() {
            return roll1;
        }
        return Formulae::calculate_rare_drop(player);
    }
    pub fn calculate_rare_drop(player: &Player) -> i32 {
        return Formulae::weighted_random_choice_3(&Formulae::rareDropIDs().get(), &Formulae::rareDropWeights().get(), ItemId::NOTHING.id());
    }
    pub fn is_unid_herb(item: &Item) -> bool {
        return DataConversions::in_array(&Formulae::unidentifiedHerbs().get(), item.get_catalog_id());
    }
}
