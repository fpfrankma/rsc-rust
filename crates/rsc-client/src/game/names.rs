//! Fixed lists that the client does not read from the cache.

/// Which part of a character to draw first, for each of the eight directions.
pub const LAYERS: [[usize; 12]; 8] = [
    [11, 2, 9, 7, 1, 6, 10, 0, 5, 8, 3, 4],
    [11, 2, 9, 7, 1, 6, 10, 0, 5, 8, 3, 4],
    [11, 3, 2, 9, 7, 1, 6, 10, 0, 5, 8, 4],
    [3, 4, 2, 9, 7, 1, 6, 10, 8, 11, 0, 5],
    [3, 4, 2, 9, 7, 1, 6, 10, 8, 11, 0, 5],
    [4, 3, 2, 9, 7, 1, 6, 10, 8, 11, 0, 5],
    [11, 4, 2, 9, 7, 1, 6, 10, 0, 5, 8, 3],
    [11, 2, 9, 7, 1, 6, 10, 0, 5, 8, 4, 3],
];

pub const QUESTS: [&str; 50] = [
    "Black knight's fortress", "Cook's assistant", "Demon slayer", "Doric's quest", "The restless ghost",
    "Goblin diplomacy", "Ernest the chicken", "Imp catcher", "Pirate's treasure", "Prince Ali rescue",
    "Romeo & Juliet", "Sheep shearer", "Shield of Arrav", "The knight's sword", "Vampire slayer", "Witch's potion",
    "Dragon slayer", "Witch's house (members)", "Lost city (members)", "Hero's quest (members)",
    "Druidic ritual (members)", "Merlin's crystal (members)", "Scorpion catcher (members)", "Family crest (members)",
    "Tribal totem (members)", "Fishing contest (members)", "Monk's friend (members)", "Temple of Ikov (members)",
    "Clock tower (members)", "The Holy Grail (members)", "Fight Arena (members)", "Tree Gnome Village (members)",
    "The Hazeel Cult (members)", "Sheep Herder (members)", "Plague City (members)", "Sea Slug (members)",
    "Waterfall quest (members)", "Biohazard (members)", "Jungle potion (members)", "Grand tree (members)",
    "Shilo village (members)", "Underground pass (members)", "Observatory quest (members)", "Tourist trap (members)",
    "Watchtower (members)", "Dwarf Cannon (members)", "Murder Mystery (members)", "Digsite (members)",
    "Gertrude's Cat (members)", "Legend's Quest (members)",
];

pub const SKILLS: [&str; 18] = [
    "Attack", "Defense", "Strength", "Hits", "Ranged", "Prayer", "Magic", "Cooking", "Woodcutting", "Fletching",
    "Fishing", "Firemaking", "Crafting", "Smithing", "Mining", "Herblaw", "Agility", "Thieving",
];

pub const SKILLS_SHORT: [&str; 18] = [
    "Attack", "Defense", "Strength", "Hits", "Ranged", "Prayer", "Magic", "Cooking", "Woodcut", "Fletching",
    "Fishing", "Firemaking", "Crafting", "Smithing", "Mining", "Herblaw", "Agility", "Thieving",
];

pub const EQUIPMENT_STATS: [&str; 5] = ["Armour", "WeaponAim", "WeaponPower", "Magic", "Prayer"];

pub const HAIR: [i32; 10] =
    [0xffc030, 0xffa040, 0x805030, 0x604020, 0x303030, 0xff6020, 0xff4000, 0xffffff, 0x00ff00, 0x00ffff];

pub const CLOTHES: [i32; 15] = [
    0xff0000, 0xff8000, 0xffe000, 0xa0e000, 0x00e000, 0x008000, 0x00a080, 0x00b0ff, 0x0080ff, 0x0030f0, 0xe000e0, 0x303030,
    0x604000, 0x805000, 0xffffff,
];

pub const SKIN: [i32; 5] = [0xecded0, 0xccb366, 0xb38c40, 0x997326, 0x906020];

pub const REPORTS: [&str; 12] = [
    "1: Offensive language", "2: Item scamming", "3: Password scamming", "4: Bug abuse",
    "5: Jagex Staff impersonation", "6: Account sharing/trading", "7: Macroing", "8: Mutiple logging in",
    "9: Encouraging others to break rules", "10: Misuse of customer support", "11: Advertising / website",
    "12: Real world item trading",
];
