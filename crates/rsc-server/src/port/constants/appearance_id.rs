// Translated from com.openrsc.server.constants.AppearanceId by tools/translate. Do not edit.

use crate::prelude::*;

java_enum! {
    pub AppearanceId(AppearanceIdFields) "com.openrsc.server.constants.AppearanceId" [] {
        appearance_id: i32,
        wield_position: i32,
    }
    constants {
        NOTHING = 0 => |it| it.init(0, AppearanceSlots::ANY);
        SHORT_HAIR = 1 => |it| it.init(1, AppearanceSlots::HEAD);
        MALE_BODY = 2 => |it| it.init(2, AppearanceSlots::SHIRT);
        COLOURED_PANTS = 3 => |it| it.init(3, AppearanceSlots::PANTS);
        LONG_HAIR = 4 => |it| it.init(4, AppearanceSlots::HEAD);
        FEMALE_BODY = 5 => |it| it.init(5, AppearanceSlots::SHIRT);
        SHORT_HAIR_2 = 6 => |it| it.init(6, AppearanceSlots::HEAD);
        LONG_BEARDED_HEAD = 7 => |it| it.init(7, AppearanceSlots::HEAD);
        BALD_HEAD = 8 => |it| it.init(8, AppearanceSlots::HEAD);
        CHEFS_HAT = 9 => |it| it.init(9, AppearanceSlots::HAT);
        WHITE_APRON = 10 => |it| it.init(10, AppearanceSlots::AMULET);
        BROWN_APRON = 11 => |it| it.init(11, AppearanceSlots::AMULET);
        LEATHER_BOOTS = 12 => |it| it.init(12, AppearanceSlots::BOOTS);
        LARGE_BRONZE_HELMET = 13 => |it| it.init(13, AppearanceSlots::HAT);
        LARGE_IRON_HELMET = 14 => |it| it.init(14, AppearanceSlots::HAT);
        LARGE_STEEL_HELMET = 15 => |it| it.init(15, AppearanceSlots::HAT);
        LARGE_MITHRIL_HELMET = 16 => |it| it.init(16, AppearanceSlots::HAT);
        LARGE_ADAMANTITE_HELMET = 17 => |it| it.init(17, AppearanceSlots::HAT);
        LARGE_RUNE_HELMET = 18 => |it| it.init(18, AppearanceSlots::HAT);
        LARGE_BLACK_HELMET = 19 => |it| it.init(19, AppearanceSlots::HAT);
        LARGE_WHITE_HELMET = 20 => |it| it.init(20, AppearanceSlots::HAT);
        BRONZE_CHAIN_MAIL_BODY = 21 => |it| it.init(21, AppearanceSlots::BODY);
        IRON_CHAIN_MAIL_BODY = 22 => |it| it.init(22, AppearanceSlots::BODY);
        STEEL_CHAIN_MAIL_BODY = 23 => |it| it.init(23, AppearanceSlots::BODY);
        MITHRIL_CHAIN_MAIL_BODY = 24 => |it| it.init(24, AppearanceSlots::BODY);
        ADAMANTITE_CHAIN_MAIL_BODY = 25 => |it| it.init(25, AppearanceSlots::BODY);
        RUNE_CHAIN_MAIL_BODY = 26 => |it| it.init(26, AppearanceSlots::BODY);
        BLACK_CHAIN_MAIL_BODY = 27 => |it| it.init(27, AppearanceSlots::BODY);
        BRONZE_PLATE_MAIL_BODY = 28 => |it| it.init(28, AppearanceSlots::BODY);
        IRON_PLATE_MAIL_BODY = 29 => |it| it.init(29, AppearanceSlots::BODY);
        STEEL_PLATE_MAIL_BODY = 30 => |it| it.init(30, AppearanceSlots::BODY);
        MITHRIL_PLATE_MAIL_BODY = 31 => |it| it.init(31, AppearanceSlots::BODY);
        ADAMANTITE_PLATE_MAIL_BODY = 32 => |it| it.init(32, AppearanceSlots::BODY);
        BLACK_PLATE_MAIL_BODY = 33 => |it| it.init(33, AppearanceSlots::BODY);
        RUNE_PLATE_MAIL_BODY = 34 => |it| it.init(34, AppearanceSlots::BODY);
        WHITE_PLATE_MAIL_BODY = 35 => |it| it.init(35, AppearanceSlots::BODY);
        UNUSED_PLATE_MAIL_BODY = 36 => |it| it.init(36, AppearanceSlots::BODY);
        BRONZE_PLATE_MAIL_LEGS = 37 => |it| it.init(37, AppearanceSlots::LEGS);
        IRON_PLATE_MAIL_LEGS = 38 => |it| it.init(38, AppearanceSlots::LEGS);
        STEEL_PLATE_MAIL_LEGS = 39 => |it| it.init(39, AppearanceSlots::LEGS);
        MITHRIL_PLATE_MAIL_LEGS = 40 => |it| it.init(40, AppearanceSlots::LEGS);
        ADAMANTITE_PLATE_MAIL_LEGS = 41 => |it| it.init(41, AppearanceSlots::LEGS);
        RUNE_PLATE_MAIL_LEGS = 42 => |it| it.init(42, AppearanceSlots::LEGS);
        BLACK_PLATE_MAIL_LEGS = 43 => |it| it.init(43, AppearanceSlots::LEGS);
        WHITE_PLATE_MAIL_LEGS = 44 => |it| it.init(44, AppearanceSlots::LEGS);
        UNUSED_PLATE_MAIL_LEGS = 45 => |it| it.init(45, AppearanceSlots::LEGS);
        LEATHER_ARMOUR = 46 => |it| it.init(46, AppearanceSlots::BODY);
        LEATHER_GLOVES = 47 => |it| it.init(47, AppearanceSlots::GLOVES);
        BRONZE_SWORD = 48 => |it| it.init(48, AppearanceSlots::WEAPON);
        IRON_SWORD = 49 => |it| it.init(49, AppearanceSlots::WEAPON);
        STEEL_SWORD = 50 => |it| it.init(50, AppearanceSlots::WEAPON);
        MITHRIL_SWORD = 51 => |it| it.init(51, AppearanceSlots::WEAPON);
        ADAMANTITE_SWORD = 52 => |it| it.init(52, AppearanceSlots::WEAPON);
        RUNE_SWORD = 53 => |it| it.init(53, AppearanceSlots::WEAPON);
        BLACK_SWORD = 54 => |it| it.init(54, AppearanceSlots::WEAPON);
        FEMALE_BRONZE_PLATE_MAIL_TOP = 55 => |it| it.init(55, AppearanceSlots::BODY);
        FEMALE_IRON_PLATE_MAIL_TOP = 56 => |it| it.init(56, AppearanceSlots::BODY);
        FEMALE_STEEL_PLATE_MAIL_TOP = 57 => |it| it.init(57, AppearanceSlots::BODY);
        FEMALE_MITHRIL_PLATE_MAIL_TOP = 58 => |it| it.init(58, AppearanceSlots::BODY);
        FEMALE_ADAMANTITE_PLATE_MAIL_TOP = 59 => |it| it.init(59, AppearanceSlots::BODY);
        FEMALE_RUNE_PLATE_MAIL_TOP = 60 => |it| it.init(60, AppearanceSlots::BODY);
        FEMALE_BLACK_PLATE_MAIL_TOP = 61 => |it| it.init(61, AppearanceSlots::BODY);
        WHITE_APRON_2 = 62 => |it| it.init(62, AppearanceSlots::AMULET);
        RED_CAPE = 63 => |it| it.init(63, AppearanceSlots::CAPE);
        BLACK_CAPE = 64 => |it| it.init(64, AppearanceSlots::CAPE);
        BLUE_CAPE = 65 => |it| it.init(65, AppearanceSlots::CAPE);
        GREEN_CAPE = 66 => |it| it.init(66, AppearanceSlots::CAPE);
        YELLOW_CAPE = 67 => |it| it.init(67, AppearanceSlots::CAPE);
        ORANGE_CAPE = 68 => |it| it.init(68, AppearanceSlots::CAPE);
        PURPLE_CAPE = 69 => |it| it.init(69, AppearanceSlots::CAPE);
        MEDIUM_BRONZE_HELMET = 70 => |it| it.init(70, AppearanceSlots::HAT);
        MEDIUM_IRON_HELMET = 71 => |it| it.init(71, AppearanceSlots::HAT);
        MEDIUM_STEEL_HELMET = 72 => |it| it.init(72, AppearanceSlots::HAT);
        MEDIUM_MITHRIL_HELMET = 73 => |it| it.init(73, AppearanceSlots::HAT);
        MEDIUM_ADAMANTITE_HELMET = 74 => |it| it.init(74, AppearanceSlots::HAT);
        MEDIUM_RUNE_HELMET = 75 => |it| it.init(75, AppearanceSlots::HAT);
        MEDIUM_BLACK_HELMET = 76 => |it| it.init(76, AppearanceSlots::HAT);
        WIZARDS_ROBE = 77 => |it| it.init(77, AppearanceSlots::BODY);
        WIZARDSHAT = 78 => |it| it.init(78, AppearanceSlots::HAT);
        DARKWIZARDSHAT = 79 => |it| it.init(79, AppearanceSlots::HAT);
        SILVER_NECKLACE = 80 => |it| it.init(80, AppearanceSlots::AMULET);
        GOLD_NECKLACE = 81 => |it| it.init(81, AppearanceSlots::AMULET);
        BLUE_SKIRT = 82 => |it| it.init(82, AppearanceSlots::LEGS);
        DARKWIZARDS_ROBE = 83 => |it| it.init(83, AppearanceSlots::BODY);
        SARADOMIN_MONK_ROBE = 84 => |it| it.init(84, AppearanceSlots::BODY);
        ZAMORAK_MONK_ROBE = 85 => |it| it.init(85, AppearanceSlots::BODY);
        DRUID_ROBE = 86 => |it| it.init(86, AppearanceSlots::BODY);
        DRUID_SKIRT = 87 => |it| it.init(87, AppearanceSlots::LEGS);
        SARADOMIN_MONK_SKIRT = 88 => |it| it.init(88, AppearanceSlots::LEGS);
        BLACK_SKIRT = 89 => |it| it.init(89, AppearanceSlots::LEGS);
        PINK_SKIRT = 90 => |it| it.init(90, AppearanceSlots::LEGS);
        ZAMORAK_MONK_SKIRT = 91 => |it| it.init(91, AppearanceSlots::LEGS);
        BRONZE_PLATED_SKIRT = 92 => |it| it.init(92, AppearanceSlots::LEGS);
        IRON_PLATED_SKIRT = 93 => |it| it.init(93, AppearanceSlots::LEGS);
        STEEL_PLATED_SKIRT = 94 => |it| it.init(94, AppearanceSlots::LEGS);
        MITHRIL_PLATED_SKIRT = 95 => |it| it.init(95, AppearanceSlots::LEGS);
        ADAMANTITE_PLATED_SKIRT = 96 => |it| it.init(96, AppearanceSlots::LEGS);
        RUNE_PLATED_SKIRT = 97 => |it| it.init(97, AppearanceSlots::LEGS);
        BRONZE_SQUARE_SHIELD = 98 => |it| it.init(98, AppearanceSlots::SHIELD);
        IRON_SQUARE_SHIELD = 99 => |it| it.init(99, AppearanceSlots::SHIELD);
        STEEL_SQUARE_SHIELD = 100 => |it| it.init(100, AppearanceSlots::SHIELD);
        MITHRIL_SQUARE_SHIELD = 101 => |it| it.init(101, AppearanceSlots::SHIELD);
        ADAMANTITE_SQUARE_SHIELD = 102 => |it| it.init(102, AppearanceSlots::SHIELD);
        RUNE_SQUARE_SHIELD = 103 => |it| it.init(103, AppearanceSlots::SHIELD);
        BLACK_SQUARE_SHIELD = 104 => |it| it.init(104, AppearanceSlots::SHIELD);
        ANTI_DRAGON_BREATH_SHIELD = 105 => |it| it.init(105, AppearanceSlots::SHIELD);
        WOODEN_SHIELD = 106 => |it| it.init(106, AppearanceSlots::SHIELD);
        CROSSBOW = 107 => |it| it.init(107, AppearanceSlots::WEAPON);
        LONGBOW = 108 => |it| it.init(108, AppearanceSlots::WEAPON);
        BRONZE_BATTLEAXE = 109 => |it| it.init(109, AppearanceSlots::WEAPON);
        IRON_BATTLEAXE = 110 => |it| it.init(110, AppearanceSlots::WEAPON);
        STEEL_BATTLEAXE = 111 => |it| it.init(111, AppearanceSlots::WEAPON);
        MITHRIL_BATTLEAXE = 112 => |it| it.init(112, AppearanceSlots::WEAPON);
        ADAMANTITE_BATTLEAXE = 113 => |it| it.init(113, AppearanceSlots::WEAPON);
        RUNE_BATTLEAXE = 114 => |it| it.init(114, AppearanceSlots::WEAPON);
        BLACK_BATTLEAXE = 115 => |it| it.init(115, AppearanceSlots::WEAPON);
        BRONZE_MACE = 116 => |it| it.init(116, AppearanceSlots::WEAPON);
        IRON_MACE = 117 => |it| it.init(117, AppearanceSlots::WEAPON);
        STEEL_MACE = 118 => |it| it.init(118, AppearanceSlots::WEAPON);
        MITHRIL_MACE = 119 => |it| it.init(119, AppearanceSlots::WEAPON);
        ADAMANTITE_MACE = 120 => |it| it.init(120, AppearanceSlots::WEAPON);
        RUNE_MACE = 121 => |it| it.init(121, AppearanceSlots::WEAPON);
        BLACK_MACE = 122 => |it| it.init(122, AppearanceSlots::WEAPON);
        STAFF = 123 => |it| it.init(123, AppearanceSlots::WEAPON);
        RAT = 124 => |it| it.init(124, AppearanceSlots::NPC);
        DEMON = 125 => |it| it.init(125, AppearanceSlots::NPC);
        SPIDER = 126 => |it| it.init(126, AppearanceSlots::NPC);
        RED_SPIDER = 127 => |it| it.init(127, AppearanceSlots::NPC);
        CAMEL = 128 => |it| it.init(128, AppearanceSlots::NPC);
        COW = 129 => |it| it.init(129, AppearanceSlots::NPC);
        SHEEP = 130 => |it| it.init(130, AppearanceSlots::NPC);
        UNICORN = 131 => |it| it.init(131, AppearanceSlots::NPC);
        BEAR = 132 => |it| it.init(132, AppearanceSlots::NPC);
        CHICKEN = 133 => |it| it.init(133, AppearanceSlots::NPC);
        SKELETON = 134 => |it| it.init(134, AppearanceSlots::NPC);
        SKELETON_SCIMITAR_AND_SHIELD = 135 => |it| it.init(135, AppearanceSlots::WEAPON);
        ZOMBIE = 136 => |it| it.init(136, AppearanceSlots::NPC);
        ZOMBIE_AXE = 137 => |it| it.init(137, AppearanceSlots::WEAPON);
        GHOST = 138 => |it| it.init(138, AppearanceSlots::NPC);
        BAT = 139 => |it| it.init(139, AppearanceSlots::NPC);
        GOBLIN = 140 => |it| it.init(140, AppearanceSlots::NPC);
        GOBLIN_WITH_RED_ARMOUR = 141 => |it| it.init(141, AppearanceSlots::NPC);
        GOBLIN_WITH_GREEN_ARMOUR = 142 => |it| it.init(142, AppearanceSlots::NPC);
        GOBLIN_SPEAR = 143 => |it| it.init(143, AppearanceSlots::WEAPON);
        SCORPION = 144 => |it| it.init(144, AppearanceSlots::NPC);
        ELVARG = 145 => |it| it.init(145, AppearanceSlots::NPC);
        RED_DRAGON = 146 => |it| it.init(146, AppearanceSlots::NPC);
        BLUE_DRAGON = 147 => |it| it.init(147, AppearanceSlots::NPC);
        WHITE_WOLF = 148 => |it| it.init(148, AppearanceSlots::NPC);
        GREY_WOLF = 149 => |it| it.init(149, AppearanceSlots::NPC);
        RED_PARTY_HAT = 150 => |it| it.init(150, AppearanceSlots::HAT);
        YELLOW_PARTY_HAT = 151 => |it| it.init(151, AppearanceSlots::HAT);
        BLUE_PARTY_HAT = 152 => |it| it.init(152, AppearanceSlots::HAT);
        GREEN_PARTY_HAT = 153 => |it| it.init(153, AppearanceSlots::HAT);
        PINK_PARTY_HAT = 154 => |it| it.init(154, AppearanceSlots::HAT);
        WHITE_PARTY_HAT = 155 => |it| it.init(155, AppearanceSlots::HAT);
        ICE_GLOVES = 156 => |it| it.init(156, AppearanceSlots::GLOVES);
        FIREBIRD = 157 => |it| it.init(157, AppearanceSlots::NPC);
        UNUSED_PLATE_MAIL_TOP = 158 => |it| it.init(158, AppearanceSlots::BODY);
        SHADOW_WARRIOR_SKIRT = 159 => |it| it.init(159, AppearanceSlots::LEGS);
        GUARD_DOG = 160 => |it| it.init(160, AppearanceSlots::NPC);
        ICE_SPIDER = 161 => |it| it.init(161, AppearanceSlots::NPC);
        DRAGON_BATTLEAXE = 162 => |it| it.init(162, AppearanceSlots::WEAPON);
        DRAGON_SWORD = 163 => |it| it.init(163, AppearanceSlots::WEAPON);
        RIGHT_EYEPATCH = 164 => |it| it.init(164, AppearanceSlots::HAT);
        BLACK_DEMON = 165 => |it| it.init(165, AppearanceSlots::NPC);
        BLACK_DRAGON = 166 => |it| it.init(166, AppearanceSlots::NPC);
        POISON_SPIDER = 167 => |it| it.init(167, AppearanceSlots::NPC);
        HELLHOUND = 168 => |it| it.init(168, AppearanceSlots::NPC);
        BLACK_UNICORN = 169 => |it| it.init(169, AppearanceSlots::NPC);
        CHRONOZON = 170 => |it| it.init(170, AppearanceSlots::NPC);
        SHADOW_SPIDER = 171 => |it| it.init(171, AppearanceSlots::NPC);
        PENDANT_OF_LUCIEN = 172 => |it| it.init(172, AppearanceSlots::AMULET);
        DUNGEON_RAT = 173 => |it| it.init(173, AppearanceSlots::NPC);
        KHAZARD_HELMET = 174 => |it| it.init(174, AppearanceSlots::HAT);
        KHAZARD_CHAINMAIL = 175 => |it| it.init(175, AppearanceSlots::BODY);
        ZAMORAK_WIZARDSHAT = 176 => |it| it.init(176, AppearanceSlots::HAT);
        MOURNER_LEGS = 177 => |it| it.init(177, AppearanceSlots::PANTS);
        GAS_MASK = 178 => |it| it.init(178, AppearanceSlots::HAT);
        DRAGON_MEDIUM_HELMET = 179 => |it| it.init(179, AppearanceSlots::HAT);
        JUNGLE_SPIDER = 180 => |it| it.init(180, AppearanceSlots::NPC);
        SPEAR = 181 => |it| it.init(181, AppearanceSlots::WEAPON);
        GREEN_HALLOWEEN_MASK = 182 => |it| it.init(182, AppearanceSlots::HAT);
        PRIEST_ROBE = 183 => |it| it.init(183, AppearanceSlots::BODY);
        PRIEST_GOWN = 184 => |it| it.init(184, AppearanceSlots::LEGS);
        RED_HALLOWEEN_MASK = 185 => |it| it.init(185, AppearanceSlots::HAT);
        BLUE_HALLOWEEN_MASK = 186 => |it| it.init(186, AppearanceSlots::HAT);
        PASTEL_PINK_GNOME_SKIRT = 187 => |it| it.init(187, AppearanceSlots::LEGS);
        PASTEL_GREEN_GNOME_SKIRT = 188 => |it| it.init(188, AppearanceSlots::LEGS);
        PASTEL_BLUE_GNOME_SKIRT = 189 => |it| it.init(189, AppearanceSlots::LEGS);
        PASTEL_YELLOW_GNOME_SKIRT = 190 => |it| it.init(190, AppearanceSlots::LEGS);
        PASTEL_CYAN_GNOME_SKIRT = 191 => |it| it.init(191, AppearanceSlots::LEGS);
        PASTEL_PINK_GNOMESHAT = 192 => |it| it.init(192, AppearanceSlots::HAT);
        PASTEL_GREEN_GNOMESHAT = 193 => |it| it.init(193, AppearanceSlots::HAT);
        PASTEL_BLUE_GNOMESHAT = 194 => |it| it.init(194, AppearanceSlots::HAT);
        PASTEL_YELLOW_GNOMESHAT = 195 => |it| it.init(195, AppearanceSlots::HAT);
        PASTEL_CYAN_GNOMESHAT = 196 => |it| it.init(196, AppearanceSlots::HAT);
        PASTEL_PINK_GNOME_TOP = 197 => |it| it.init(197, AppearanceSlots::BODY);
        PASTEL_GREEN_GNOME_TOP = 198 => |it| it.init(198, AppearanceSlots::BODY);
        PASTEL_BLUE_GNOME_TOP = 199 => |it| it.init(199, AppearanceSlots::BODY);
        PASTEL_YELLOW_GNOME_TOP = 200 => |it| it.init(200, AppearanceSlots::BODY);
        PASTEL_CYAN_GNOME_TOP = 201 => |it| it.init(201, AppearanceSlots::BODY);
        GREEN_ROBE = 202 => |it| it.init(202, AppearanceSlots::BODY);
        GREEN_SKIRT = 203 => |it| it.init(203, AppearanceSlots::LEGS);
        PASTEL_PINK_GNOME_BOOTS = 204 => |it| it.init(204, AppearanceSlots::BOOTS);
        PASTEL_GREEN_GNOME_BOOTS = 205 => |it| it.init(205, AppearanceSlots::BOOTS);
        PASTEL_BLUE_GNOME_BOOTS = 206 => |it| it.init(206, AppearanceSlots::BOOTS);
        PASTEL_YELLOW_GNOME_BOOTS = 207 => |it| it.init(207, AppearanceSlots::BOOTS);
        PASTEL_CYAN_GNOME_BOOTS = 208 => |it| it.init(208, AppearanceSlots::BOOTS);
        SANTA_HAT = 209 => |it| it.init(209, AppearanceSlots::HAT);
        STAFF_OF_IBAN = 210 => |it| it.init(210, AppearanceSlots::WEAPON);
        SOULESS = 211 => |it| it.init(211, AppearanceSlots::NPC);
        DESERT_BOOTS = 212 => |it| it.init(212, AppearanceSlots::BOOTS);
        WHITE_PANTS = 213 => |it| it.init(213, AppearanceSlots::PANTS);
        SLAVES_ROBE_TOP = 214 => |it| it.init(214, AppearanceSlots::BODY);
        SLAVES_ROBE_BOTTOM = 215 => |it| it.init(215, AppearanceSlots::LEGS);
        AL_SHABIM_CAPE = 216 => |it| it.init(216, AppearanceSlots::CAPE);
        DESERT_WOLF = 217 => |it| it.init(217, AppearanceSlots::NPC);
        BUNNY_EARS = 218 => |it| it.init(218, AppearanceSlots::HAT);
        STAFF_OF_SARADOMIN = 219 => |it| it.init(219, AppearanceSlots::WEAPON);
        GUJOU_RUNE_SPEAR = 220 => |it| it.init(220, AppearanceSlots::WEAPON);
        GUJUO_SKIRT = 221 => |it| it.init(221, AppearanceSlots::LEGS);
        GUJUO_ROBE_TOP = 222 => |it| it.init(222, AppearanceSlots::BODY);
        KARAMJA_WOLF = 223 => |it| it.init(223, AppearanceSlots::NPC);
        OOMLIE_BIRD = 224 => |it| it.init(224, AppearanceSlots::NPC);
        DRAGON_SQUARE_SHIELD = 225 => |it| it.init(225, AppearanceSlots::SHIELD);
        CAPE_OF_LEGENDS = 226 => |it| it.init(226, AppearanceSlots::CAPE);
        SHADOW_WARRIOR_BOOTS = 227 => |it| it.init(227, AppearanceSlots::BOOTS);
        SHADOW_WARRIOR_ROBE = 228 => |it| it.init(228, AppearanceSlots::BODY);
        SCYTHE = 229 => |it| it.init(229, AppearanceSlots::WEAPON);
        BUNNY = 230 => |it| it.init(473, AppearanceSlots::NPC);
        DUCK = 231 => |it| it.init(474, AppearanceSlots::NPC);
        BUNNY_MORPH = 232 => |it| it.init(475, AppearanceSlots::MORPHING_RING);
        EGG_MORPH = 233 => |it| it.init(476, AppearanceSlots::MORPHING_RING);
        DEATH_MASK = 234 => |it| it.init(484, AppearanceSlots::HAT);
        YOYO_IN_HAND = 235 => |it| it.init(485, AppearanceSlots::WEAPON);
        YOYO_UP_DOWN_ANIM1 = 236 => |it| it.init(486, AppearanceSlots::WEAPON);
        YOYO_UP_DOWN_ANIM2 = 237 => |it| it.init(487, AppearanceSlots::WEAPON);
        YOYO_UP_DOWN_ANIM3 = 238 => |it| it.init(488, AppearanceSlots::WEAPON);
        YOYO_UP_DOWN_ANIM4 = 239 => |it| it.init(489, AppearanceSlots::WEAPON);
        YOYO_CRAZY_1_OCLOCK = 240 => |it| it.init(490, AppearanceSlots::WEAPON);
        YOYO_CRAZY_2_OCLOCK = 241 => |it| it.init(491, AppearanceSlots::WEAPON);
        YOYO_CRAZY_3_OCLOCK = 242 => |it| it.init(492, AppearanceSlots::WEAPON);
        YOYO_CRAZY_4_OCLOCK = 243 => |it| it.init(493, AppearanceSlots::WEAPON);
        YOYO_CRAZY_5_OCLOCK = 244 => |it| it.init(494, AppearanceSlots::WEAPON);
        YOYO_CRAZY_7_OCLOCK = 245 => |it| it.init(495, AppearanceSlots::WEAPON);
        YOYO_CRAZY_8_OCLOCK = 246 => |it| it.init(496, AppearanceSlots::WEAPON);
        YOYO_CRAZY_9_OCLOCK = 247 => |it| it.init(497, AppearanceSlots::WEAPON);
        YOYO_CRAZY_10_OCLOCK = 248 => |it| it.init(498, AppearanceSlots::WEAPON);
        YOYO_CRAZY_11_OCLOCK = 249 => |it| it.init(499, AppearanceSlots::WEAPON);
        YOYO_CRAZY_12_OCLOCK = 250 => |it| it.init(500, AppearanceSlots::WEAPON);
        OGRE_EARS = 251 => |it| it.init(501, AppearanceSlots::HAT);
        LEATHER_VEST = 252 => |it| it.init(502, AppearanceSlots::BODY);
        AGILITY_CAPE = 253 => |it| it.init(512, AppearanceSlots::CAPE);
        DEFENSE_CAPE = 254 => |it| it.init(513, AppearanceSlots::CAPE);
        FIREMAKING_CAPE = 255 => |it| it.init(514, AppearanceSlots::CAPE);
        HERBLAW_CAPE = 256 => |it| it.init(515, AppearanceSlots::CAPE);
        HITS_CAPE = 257 => |it| it.init(516, AppearanceSlots::CAPE);
        PRAYER_CAPE = 258 => |it| it.init(517, AppearanceSlots::CAPE);
        RANGED_CAPE = 259 => |it| it.init(518, AppearanceSlots::CAPE);
        WOODCUTTING_CAPE = 260 => |it| it.init(519, AppearanceSlots::CAPE);
        HARVESTING_CAPE = 261 => |it| it.init(520, AppearanceSlots::CAPE);
        RUNECRAFT_CAPE = 262 => |it| it.init(521, AppearanceSlots::CAPE);
        QUEST_CAPE = 263 => |it| it.init(522, AppearanceSlots::CAPE);
        MAX_CAPE = 264 => |it| it.init(523, AppearanceSlots::CAPE);
        BRONZE_CHAIN_MAIL_TOP = 265 => |it| it.init(524, AppearanceSlots::BODY);
        IRON_CHAIN_MAIL_TOP = 266 => |it| it.init(525, AppearanceSlots::BODY);
        STEEL_CHAIN_MAIL_TOP = 267 => |it| it.init(526, AppearanceSlots::BODY);
        MITHRIL_CHAIN_MAIL_TOP = 268 => |it| it.init(527, AppearanceSlots::BODY);
        ADAMANTITE_CHAIN_MAIL_TOP = 269 => |it| it.init(528, AppearanceSlots::BODY);
        RUNE_CHAIN_MAIL_TOP = 270 => |it| it.init(529, AppearanceSlots::BODY);
        BLACK_CHAIN_MAIL_TOP = 271 => |it| it.init(530, AppearanceSlots::BODY);
        DRAGON_SCALE_MAIL_TOP = 272 => |it| it.init(531, AppearanceSlots::BODY);
        SKELETON_MORPH = 273 => |it| it.init(542, AppearanceSlots::MORPHING_RING);
    }
}

impl AppearanceId {
    pub const SLOT_NPC: i32 = -2;
    pub const SLOT_ANY: i32 = -1;
    pub const SLOT_HEAD: i32 = 0;
    pub const SLOT_SHIRT: i32 = 1;
    pub const SLOT_PANTS: i32 = 2;
    pub const SLOT_SHIELD: i32 = 3;
    pub const SLOT_WEAPON: i32 = 4;
    pub const SLOT_HAT: i32 = 5;
    pub const SLOT_BODY: i32 = 6;
    pub const SLOT_LEGS: i32 = 7;
    pub const SLOT_GLOVES: i32 = 8;
    pub const SLOT_BOOTS: i32 = 9;
    pub const SLOT_AMULET: i32 = 10;
    pub const SLOT_CAPE: i32 = 11;
    pub const SLOT_ARROW: i32 = 12;
    pub const SLOT_MORPHING_RING: i32 = 13;
    #[allow(non_snake_case)]
    pub fn byId() -> &'static Field<Map<Option<i32>, AppearanceId>> {
        Self::class_init();
        static_field!(Map<Option<i32>, AppearanceId> = Map::<Option<i32>, AppearanceId>::new())
    }
    fn class_init() {
        once! {
            for appearance in AppearanceId::values().each() {
                if !AppearanceId::byId().get().put(&Some(appearance.id()), &appearance).is_null() {
                    throw(Throwable::new("IllegalArgumentException", &cat!("duplicate id: ", appearance.id()).obj().text()));
                }
            }
        }
    }
    pub fn init(&self, appearance_id: i32, wield_position: i32) {
        self.f().appearance_id.set(appearance_id);
        self.f().wield_position.set(wield_position);
    }
    pub fn get_by_id(id: Option<i32>) -> AppearanceId {
        return AppearanceId::byId().get().get_or_default(&id, &AppearanceId::NOTHING);
    }
    pub fn id(&self) -> i32 {
        return self.f().appearance_id.get();
    }
    pub fn get_suggested_wield_position(&self) -> i32 {
        return self.f().wield_position.get();
    }
    pub fn maximum_animation_sprite(client_version: i32) -> i32 {
        match client_version {
            38 => {
                return AppearanceId::SCORPION.id();
            }
            140 => {
                return AppearanceId::KHAZARD_CHAINMAIL.id();
            }
            177 | 235 => {
                return AppearanceId::SCYTHE.id();
            }
            _ => {
                return i32::MAX;
            }
        }
        unreachable!()
    }
}
