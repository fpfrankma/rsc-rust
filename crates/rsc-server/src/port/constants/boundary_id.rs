// Translated from com.openrsc.server.constants.BoundaryId by tools/translate. Do not edit.

use crate::prelude::*;

java_enum! {
    pub BoundaryId(BoundaryIdFields) "com.openrsc.server.constants.BoundaryId" [] {
        boundary_id: i32,
    }
    constants {
        NOTHING = 0 => |it| it.init(-1);
        WALL = 1 => |it| it.init(0);
        DOORFRAME = 2 => |it| it.init(1);
        DOOR = 3 => |it| it.init(2);
        WINDOW_UNUSED = 4 => |it| it.init(3);
        FENCE_UNUSED = 5 => |it| it.init(4);
        RAILINGS_UNUSED = 6 => |it| it.init(5);
        STAINED_GLASS_WINDOW = 7 => |it| it.init(6);
        HIGHWALL_UNUSED = 8 => |it| it.init(7);
        DOOR_GRAY_BRICKS = 9 => |it| it.init(8);
        DOORFRAME_GRAY_BRICKS = 10 => |it| it.init(9);
        BATTLEMENT_UNUSED = 11 => |it| it.init(10);
        DOORFRAME_UNUSED = 12 => |it| it.init(11);
        SNOWWALL_UNUSED = 13 => |it| it.init(12);
        ARROWSLIT_UNUSED = 14 => |it| it.init(13);
        TIMBERWALL = 15 => |it| it.init(14);
        TIMBERWINDOW = 16 => |it| it.init(15);
        BLANK = 17 => |it| it.init(16);
        HIGHBLANK = 18 => |it| it.init(17);
        MOSSYBRICKS = 19 => |it| it.init(18);
        DOOR_PHOENIX_HQ = 20 => |it| it.init(19);
        DOOR_PHOENIX_WEAPON_KEY = 21 => |it| it.init(20);
        DOOR_BLACKARM_HQ = 22 => |it| it.init(21);
        ODD_LOOKING_WALL = 23 => |it| it.init(22);
        DOOR_BRASS_KEY = 24 => |it| it.init(23);
        WEB = 25 => |it| it.init(24);
        DOOR_ERNEST_CENTER_TOP_EAST = 26 => |it| it.init(25);
        DOOR_ERNEST_CENTER_TOP_WEST = 27 => |it| it.init(26);
        DOOR_ERNEST_CENTER_MIDDLE_EAST = 28 => |it| it.init(27);
        DOOR_ERNEST_CENTER_MIDDLE_WEST = 29 => |it| it.init(28);
        DOOR_ERNEST_LEFT_BOTTOM_EAST = 30 => |it| it.init(29);
        DOOR_ERNEST_CENTER_MIDDLE_NORTH_OR_LOCKED = 31 => |it| it.init(30);
        DOOR_ERNEST_LEFT_MIDDLE_NORTH = 32 => |it| it.init(31);
        DOOR_ERNEST_RIGHT_BOTTOM_NORTH_OR_CAULDRON = 33 => |it| it.init(32);
        DOOR_ERNEST_CENTER_BOTTOM_NORTH = 34 => |it| it.init(33);
        WINDOW_UNUSED1 = 35 => |it| it.init(34);
        DOOR_DRAYNOR_MANOR_CLOSET_KEY = 36 => |it| it.init(35);
        DOOR_DRAYNOR_MANOR_LOBBY = 37 => |it| it.init(36);
        DOOR_DRAYNOR_MANOR_BACK_DOOR = 38 => |it| it.init(37);
        DOOR_BLACK_KNIGHT_GUARD_ENTRANCE = 39 => |it| it.init(38);
        DOOR_BLACK_KNIGHT_TOWARD_MEETING = 40 => |it| it.init(39);
        DOOR_BLACK_KNIGHT_ESCAPE_MEETING = 41 => |it| it.init(40);
        CRUMBLED = 42 => |it| it.init(41);
        CAVERN = 43 => |it| it.init(42);
        DOOR_COOKING_GUILD = 44 => |it| it.init(43);
        DOOR_CHAMPIONS_GUILD = 45 => |it| it.init(44);
        DOOR_PRINCE_ALI_JAIL = 46 => |it| it.init(45);
        CAVERN2 = 47 => |it| it.init(46);
        DOOR_WYDIN_GROCERY = 48 => |it| it.init(47);
        DOOR_MELZAR_RED_KEY = 49 => |it| it.init(48);
        DOOR_MELZAR_ORANGE_KEY = 50 => |it| it.init(49);
        DOOR_MELZAR_YELLOW_KEY = 51 => |it| it.init(50);
        DOOR_MELZAR_BLUE_KEY = 52 => |it| it.init(51);
        DOOR_MELZAR_BLACK_KEY = 53 => |it| it.init(52);
        DOOR_MELZAR_MAGENTA_KEY = 54 => |it| it.init(53);
        DOOR_MELZAR_BASEMENT_FROM_OUTSIDE_OR_EXIT = 55 => |it| it.init(54);
        DOOR_MINING_GUILD = 56 => |it| it.init(55);
        WALL_UNUSED = 57 => |it| it.init(56);
        DOOR_MAP_PIECE = 58 => |it| it.init(57);
        STRANGE_LOOKING_WALL_KARAMJA_CRANDOR = 59 => |it| it.init(58);
        DOOR_DRAGON_LAIR = 60 => |it| it.init(59);
        DOOR_MAZE_KEY = 61 => |it| it.init(60);
        DOOR_UNUSED1 = 62 => |it| it.init(61);
        MEMBERRAILINGS_UNUSED = 63 => |it| it.init(62);
        DOOR_DRUIDIC_CAULDRON_GUARDED = 64 => |it| it.init(63);
        DOOR_DRUIDIC_CAULDRON_WALK = 65 => |it| it.init(64);
        MAGIC_DOOR_ENTRANA_DUNGEON = 66 => |it| it.init(65);
        DOOR_TO_LOST_CITY = 67 => |it| it.init(66);
        DOOR_LOST_CITY_MARKETPLACE = 68 => |it| it.init(67);
        DOOR_CRAFTING_GUILD = 69 => |it| it.init(68);
        DOOR_WITCHS_FRONT_KEY = 70 => |it| it.init(69);
        DOOR_WITCHS_MAIN_ROOM = 71 => |it| it.init(70);
        DOOR_WITCHS_RAT_MAGNET = 72 => |it| it.init(71);
        DOOR_WITCHS_HIDEOUT = 73 => |it| it.init(72);
        DOOR_WITCHS_SHED = 74 => |it| it.init(73);
        DOOR_HEROS_GUILD = 75 => |it| it.init(74);
        DOOR_GARV_GUARD = 76 => |it| it.init(75);
        DOOR_GRUBOR_CODE = 77 => |it| it.init(76);
        DOOR_GRIP_ROOM = 78 => |it| it.init(77);
        DOOR_CHARLIE_COOK = 79 => |it| it.init(78);
        STRANGE_PANEL_COOK = 80 => |it| it.init(79);
        DOOR_MISCELLANEOUS_KEY = 81 => |it| it.init(80);
        DOOR_GRIP_TREASURE_ROOM = 82 => |it| it.init(81);
        DOOR_LOCKED_QUEST = 83 => |it| it.init(82);
        DOOR_JAIL_KEY = 84 => |it| it.init(83);
        DOOR_DUSTY_KEY = 85 => |it| it.init(84);
        DOOR_BEGGAR_GRUM = 86 => |it| it.init(85);
        BLOCKBLANK = 87 => |it| it.init(86);
        UNUSUAL_LOOKING_WALL_SCORPION = 88 => |it| it.init(87);
        DOOR_ARDY_DUNG_SE = 89 => |it| it.init(88);
        DOOR_UNUSED2 = 90 => |it| it.init(89);
        DOOR_ARDY_DUNG_SW = 91 => |it| it.init(90);
        DOOR_PERFECT_GOLD = 92 => |it| it.init(91);
        DOOR_ARDY_DUNG_N = 93 => |it| it.init(92);
        DOOR_10_GOLD_CHEST = 94 => |it| it.init(93);
        DOOR_PICK_LOCK = 95 => |it| it.init(94);
        DOOR_ARDOUGNE_SEWER = 96 => |it| it.init(95);
        DOOR_CHAOS_DRUID_TOWER = 97 => |it| it.init(96);
        DOOR_PALADIN_CASTLE = 98 => |it| it.init(97);
        DOOR_CRATE_RIDDLE = 99 => |it| it.init(98);
        DOOR_PIRATE_HIDEOUT = 100 => |it| it.init(99);
        DOOR_ANIMATED_AXE = 101 => |it| it.init(100);
        FENCE_WITH_LOOSE_PANNELS = 102 => |it| it.init(101);
        DOOR_UNUSED3 = 103 => |it| it.init(102);
        DOOR_UNUSED4 = 104 => |it| it.init(103);
        DOOR_TEMPLE_IKOV_FEAR_ROOM = 105 => |it| it.init(104);
        DOOR_TEMPLE_IKOV_LEVER_PIECE = 106 => |it| it.init(105);
        DOOR_TEMPLE_IKOV_ICE_ARROW = 107 => |it| it.init(106);
        DOOR_TEMPLE_IKOV_LEVER_PULL = 108 => |it| it.init(107);
        DOOR_TEMPLE_IKOV_FIRE_WARRIOR = 109 => |it| it.init(108);
        DOOR_LUCIEN_HIDEOUT = 110 => |it| it.init(109);
        DOOR_SHINY_KEY = 111 => |it| it.init(110);
        RAT_CAGE = 112 => |it| it.init(111);
        DOOR_FISHING_GUILD = 113 => |it| it.init(112);
        DOOR_KHAZARD_HOUSE = 114 => |it| it.init(113);
        DOOR_KHAZARD_BFIELD_LOBBY = 115 => |it| it.init(114);
        DOOR_KHAZARD_BATTLE_FIELD = 116 => |it| it.init(115);
        DOOR_MAGIC_WHISTLE = 117 => |it| it.init(116);
        DOOR_MERLIN_LOCKED = 118 => |it| it.init(117);
        ARROWSLIT = 119 => |it| it.init(118);
        SOLIDBLANK_UNUSED = 120 => |it| it.init(119);
        DOOR_PLAGUE_UNOPENABLE = 121 => |it| it.init(120);
        DOOR_TO_BRAVEK = 122 => |it| it.init(121);
        DOOR_REHNISON_FAMILY = 123 => |it| it.init(122);
        DOOR_INFECTED_CAPTURED_ELENA = 124 => |it| it.init(123);
        LOOSE_PANEL_SEASLUG = 125 => |it| it.init(124);
        DOOR_CONTINUE_START_GUIDE = 126 => |it| it.init(125);
        PLANKSWINDOW_UNUSED = 127 => |it| it.init(126);
        LOW_FENCE_UNUSED = 128 => |it| it.init(127);
        DOOR_UNUSED5 = 129 => |it| it.init(128);
        DOOR_CONTINUE_COOKING_INSTRUCTOR = 130 => |it| it.init(129);
        DOOR_CONTINUE_COMBAT_INSTRUCTOR = 131 => |it| it.init(130);
        DOOR_CONTINUE_FISHING_INSTRUCTOR = 132 => |it| it.init(131);
        DOOR_CONTINUE_MINING_INSTRUCTOR = 133 => |it| it.init(132);
        DOOR_CONTINUE_BANK_ASSISTANT = 134 => |it| it.init(133);
        DOOR_CONTINUE_FINANCIAL_ADVISOR = 135 => |it| it.init(134);
        DOOR_WATERFALL_OLD_KEY = 136 => |it| it.init(135);
        DOOR_CONTINUE_QUEST_ADVISOR = 137 => |it| it.init(136);
        COOKING_POT_UNUSED = 138 => |it| it.init(137);
        DOOR_MOURNER_HEADQUARTERS = 139 => |it| it.init(138);
        DOOR_CONTINUE_WILDERNESS_GUIDE = 140 => |it| it.init(139);
        DOOR_CONTINUE_MAGIC_INSTRUCTOR = 141 => |it| it.init(140);
        DOOR_SICK_MOURNER = 142 => |it| it.init(141);
        DOOR_CONTINUE_COMMUNITY_INSTRUCTOR = 143 => |it| it.init(142);
        DOOR_CONTINUE_CONTROLS_GUIDE = 144 => |it| it.init(143);
        PLANKSTIMBER_UNUSED = 145 => |it| it.init(144);
        DOOR_GUIDOR_ROOM = 146 => |it| it.init(145);
        DOOR_WIZARDS_GUILD = 147 => |it| it.init(146);
        MAGIC_PORTAL_WIZARDS_GUILD_NORTH = 148 => |it| it.init(147);
        MAGIC_PORTAL_WIZARDS_GUILD_EAST = 149 => |it| it.init(148);
        MAGIC_PORTAL_WIZARDS_GUILD_SOUTH = 150 => |it| it.init(149);
        DOOR_TRAINING_OGRES_AND_PRACTICE_ZOMBIES = 151 => |it| it.init(150);
        CAVERN_WALL = 152 => |it| it.init(151);
        DOOR_ELENAS_HOUSE = 153 => |it| it.init(152);
        DOOR_ENTER_GRAND_TREE = 154 => |it| it.init(153);
        DOOR_EXIT_GRAND_TREE = 155 => |it| it.init(154);
        DOOR_GRANDTREE_1ST_UPSTAIRS_WEST_WING = 156 => |it| it.init(155);
        DOOR_GRANDTREE_1ST_UPSTAIRS_EAST_WING = 157 => |it| it.init(156);
        DOOR_GRANDTREE_2ND_UPSTAIRS_NORTH_WING = 158 => |it| it.init(157);
        DOOR_GRANDTREE_2ND_UPSTAIRS_WEST_WING = 159 => |it| it.init(158);
        DOOR_GRANDTREE_2ND_UPSTAIRS_SOUTH_WING = 160 => |it| it.init(159);
        DOOR_GRANDTREE_2ND_UPSTAIRS_EAST_WING = 161 => |it| it.init(160);
        DOOR_SHIPYARD_FOREMAN = 162 => |it| it.init(161);
        DOOR_SHORTCUT_YANILLE_DUNGEON = 163 => |it| it.init(162);
        LOW_WALL_BARBARIAN_LEFT = 164 => |it| it.init(163);
        LOW_WALL_BARBARIAN_RIGHT = 165 => |it| it.init(164);
        BLACKSMITHS_DOOR = 166 => |it| it.init(165);
        RAILINGS_UNUSED1 = 167 => |it| it.init(166);
        RAILINGS_UNDERGROUND_NE_SLAVE = 168 => |it| it.init(167);
        RAILINGS_UNDERGROUND_CAGED_UNICORN = 169 => |it| it.init(168);
        RAILINGS_UNDERGROUND_GENERIC = 170 => |it| it.init(169);
        RAILINGS_UNDERGROUND_PASSAGE = 171 => |it| it.init(170);
        RAILINGS_UNDERGROUND_KALRAG = 172 => |it| it.init(171);
        RAILINGS_UNDERGROUND_KARDIA = 173 => |it| it.init(172);
        DOOR_KARDIAS_PLACE = 174 => |it| it.init(173);
        DOORFRAME_UNUSED1 = 175 => |it| it.init(174);
        TENT_UNUSED = 176 => |it| it.init(175);
        JAIL_DOOR_SHANTAY_PASS = 177 => |it| it.init(176);
        JAIL_DOOR_MINING_CAMP = 178 => |it| it.init(177);
        WINDOW_JAIL_MINING_CAMP = 179 => |it| it.init(178);
        MAGIC_PORTAL_DECORATION_WATCHTOWER = 180 => |it| it.init(179);
        JAIL_DOOR_MINING_CAMP_DUNGEON_CAPTURED = 181 => |it| it.init(180);
        RAILINGS_REPAIR_EAST_GATE = 182 => |it| it.init(181);
        RAILINGS_REPAIR_MIDDLE = 183 => |it| it.init(182);
        RAILINGS_REPAIR_WEST_GATE = 184 => |it| it.init(183);
        RAILINGS_REPAIR_SOUTH_WEST = 185 => |it| it.init(184);
        RAILINGS_REPAIR_WEST = 186 => |it| it.init(185);
        RAILINGS_REPAIR_WESTERN_MOST = 187 => |it| it.init(186);
        CAVE_EXIT_SOUTHEAST = 188 => |it| it.init(187);
        CAVE_EXIT_NORTHWEST = 189 => |it| it.init(188);
        CAVE_EXIT_NORTH = 190 => |it| it.init(189);
        CAVE_EXIT_GUTANOTH_ENTRANCE = 191 => |it| it.init(190);
        CAVE_EXIT_EAST = 192 => |it| it.init(191);
        CAVE_EXIT_SOUTH = 193 => |it| it.init(192);
        RAILINGS_FUNCTIONAL = 194 => |it| it.init(193);
        DOOR_TO_FIX_DWARF_CANNON = 195 => |it| it.init(194);
        BATTLEMENT = 196 => |it| it.init(195);
        TENT_DOOR_GENERIC = 197 => |it| it.init(196);
        DOOR_TO_DWARF_CANNON_ENGINEER = 198 => |it| it.init(197);
        TENT_DOOR_EXPERIMENTAL_ANVIL = 199 => |it| it.init(198);
        LOW_FENCE_LUMBER_MILL = 200 => |it| it.init(199);
        STURDY_IRON_GATE = 201 => |it| it.init(200);
        BATTLEMENT_PEEK_GORAD_ISLAND = 202 => |it| it.init(201);
        WATER_UNUSED = 203 => |it| it.init(202);
        WHEAT_UNUSED = 204 => |it| it.init(203);
        JUNGLE = 205 => |it| it.init(204);
        WINDOW_MURDER_MYSTERY = 206 => |it| it.init(205);
        RUT = 207 => |it| it.init(206);
        CRUMBLED_CAVERN_1 = 208 => |it| it.init(207);
        CRUMBLED_CAVERN_2 = 209 => |it| it.init(208);
        CAVERNHOLE = 210 => |it| it.init(209);
        FLAMEWALL = 211 => |it| it.init(210);
        RUINED_WALL = 212 => |it| it.init(211);
        ANCIENT_WALL = 213 => |it| it.init(212);
        DOOR_CONTINUE_FATIGUE_EXPERT = 214 => |it| it.init(213);
    }
}

impl BoundaryId {
    #[allow(non_snake_case)]
    pub fn byId() -> &'static Field<Map<Option<i32>, BoundaryId>> {
        Self::class_init();
        static_field!(Map<Option<i32>, BoundaryId> = Map::<Option<i32>, BoundaryId>::new())
    }
    fn class_init() {
        once! {
            for boundary in BoundaryId::values().each() {
                if !BoundaryId::byId().get().put(&Some(boundary.id()), &boundary).is_null() {
                    throw(Throwable::new("IllegalArgumentException", &cat!("duplicate id: ", boundary.id()).obj().text()));
                }
            }
        }
    }
    pub fn init(&self, boundary_id: i32) {
        self.f().boundary_id.set(boundary_id);
    }
    pub fn get_by_id(id: Option<i32>) -> BoundaryId {
        return BoundaryId::byId().get().get_or_default(&id, &BoundaryId::NOTHING);
    }
    pub fn id(&self) -> i32 {
        return self.f().boundary_id.get();
    }
}
