// Translated from com.openrsc.server.constants.Quests by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub ServerConstantsQuests(ServerConstantsQuestsFields): Obj, "com.openrsc.server.constants.Quests" [] {
        constants: Constants,
    }
    methods {
    }
}

impl ServerConstantsQuests {
    pub const BLACK_KNIGHTS_FORTRESS: i32 = 0;
    pub const COOKS_ASSISTANT: i32 = 1;
    pub const DEMON_SLAYER: i32 = 2;
    pub const DORICS_QUEST: i32 = 3;
    pub const THE_RESTLESS_GHOST: i32 = 4;
    pub const GOBLIN_DIPLOMACY: i32 = 5;
    pub const ERNEST_THE_CHICKEN: i32 = 6;
    pub const IMP_CATCHER: i32 = 7;
    pub const PIRATES_TREASURE: i32 = 8;
    pub const PRINCE_ALI_RESCUE: i32 = 9;
    pub const ROMEO_N_JULIET: i32 = 10;
    pub const SHEEP_SHEARER: i32 = 11;
    pub const SHIELD_OF_ARRAV: i32 = 12;
    pub const THE_KNIGHTS_SWORD: i32 = 13;
    pub const VAMPIRE_SLAYER: i32 = 14;
    pub const WITCHS_POTION: i32 = 15;
    pub const DRAGON_SLAYER: i32 = 16;
    pub const WITCHS_HOUSE: i32 = 17;
    pub const LOST_CITY: i32 = 18;
    pub const HEROS_QUEST: i32 = 19;
    pub const DRUIDIC_RITUAL: i32 = 20;
    pub const MERLINS_CRYSTAL: i32 = 21;
    pub const SCORPION_CATCHER: i32 = 22;
    pub const FAMILY_CREST: i32 = 23;
    pub const TRIBAL_TOTEM: i32 = 24;
    pub const FISHING_CONTEST: i32 = 25;
    pub const MONKS_FRIEND: i32 = 26;
    pub const TEMPLE_OF_IKOV: i32 = 27;
    pub const CLOCK_TOWER: i32 = 28;
    pub const THE_HOLY_GRAIL: i32 = 29;
    pub const FIGHT_ARENA: i32 = 30;
    pub const TREE_GNOME_VILLAGE: i32 = 31;
    pub const THE_HAZEEL_CULT: i32 = 32;
    pub const SHEEP_HERDER: i32 = 33;
    pub const PLAGUE_CITY: i32 = 34;
    pub const SEA_SLUG: i32 = 35;
    pub const WATERFALL_QUEST: i32 = 36;
    pub const BIOHAZARD: i32 = 37;
    pub const JUNGLE_POTION: i32 = 38;
    pub const GRAND_TREE: i32 = 39;
    pub const SHILO_VILLAGE: i32 = 40;
    pub const UNDERGROUND_PASS: i32 = 41;
    pub const OBSERVATORY_QUEST: i32 = 42;
    pub const TOURIST_TRAP: i32 = 43;
    pub const WATCHTOWER: i32 = 44;
    pub const DWARF_CANNON: i32 = 45;
    pub const MURDER_MYSTERY: i32 = 46;
    pub const DIGSITE: i32 = 47;
    pub const GERTRUDES_CAT: i32 = 48;
    pub const LEGENDS_QUEST: i32 = 49;
    pub const RUNE_MYSTERIES: i32 = 50;
    pub const PEELING_THE_ONION: i32 = 51;
    pub const QUEST_STAGE_NOT_STARTED: i32 = 0;
    pub const QUEST_STAGE_COMPLETED: i32 = -1;
    pub fn new(constants: &Constants) -> Self {
        let this = Self::create();
        this.init(constants);
        this
    }
    pub fn init(&self, constants: &Constants) {
        self.f().constants.set(constants.clone());
    }
}
