// Translated from com.openrsc.server.content.EnchantedCrowns by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub EnchantedCrowns(EnchantedCrownsFields): Obj, "com.openrsc.server.content.EnchantedCrowns" [] {
    }
    methods {
    }
}

impl EnchantedCrowns {
    pub const DEW_CROWN_USES: i32 = 30;
    pub const MIMICRY_CROWN_USES: i32 = 20;
    pub const ARTISAN_CROWN_USES: i32 = 15;
    pub const ITEMS_CROWN_USES: i32 = 10;
    pub const HERBALIST_CROWN_USES: i32 = 5;
    pub const OCCULT_CROWN_USES: i32 = 5;
    pub fn should_activate(player: &Player, crown: ItemId) -> bool {
        return false;
    }
    pub fn use_charge(player: &Player, crown: ItemId) {
        return;
    }
    pub fn give_bones_experience(player: &Player, item: &Item) {
        let mut prayer_skill_ids: Array<i32> = null();
        prayer_skill_ids = arr!([Skill::PRAYER().get().id().unwrap()]);
        let factor: i32 = 2;
        let mut skill_xp: i32 = 0;
        match ItemId::get_by_id(Some(item.get_catalog_id())).checked() {
            ItemId::BONES => {
                skill_xp = 2 * 15;
            }
            ItemId::BAT_BONES => {
                skill_xp = 2 * 18;
            }
            ItemId::BIG_BONES => {
                skill_xp = 2 * 50;
            }
            ItemId::DRAGON_BONES => {
                skill_xp = 2 * 240;
            }
            _ => {
                player.message(&s("Nothing interesting happens"));
            }
        }
        if skill_xp > 0 {
            for pray_skill_id in prayer_skill_ids.each() {
                player.inc_exp(pray_skill_id, skill_xp / factor, true);
            }
        }
    }
    pub fn give_herb_experience(player: &Player, item: &Item) {
        let herb_def: ItemUnIdentHerbDef = item.get_un_ident_herb_def(&player.get_world());
        if herb_def.is_null() {
            return;
        }
        player.inc_exp(Skill::HERBLAW().get().id().unwrap(), herb_def.get_exp(), true);
    }
}
