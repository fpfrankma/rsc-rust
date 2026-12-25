// Translated from com.openrsc.server.net.rsc.enums.OpcodeOut by tools/translate. Do not edit.

use crate::prelude::*;

java_enum! {
    pub OpcodeOut(OpcodeOutFields) "com.openrsc.server.net.rsc.enums.OpcodeOut" [] {
    }
    constants {
        SEND_LOGOUT_REQUEST_CONFIRM = 0 => |it| it.init();
        SEND_QUESTS = 1 => |it| it.init();
        SEND_DUEL_OPPONENTS_ITEMS = 2 => |it| it.init();
        SEND_TRADE_ACCEPTED = 3 => |it| it.init();
        SEND_SERVER_CONFIGS = 4 => |it| it.init();
        SEND_TRADE_OPEN_CONFIRM = 5 => |it| it.init();
        SEND_WORLD_INFO = 6 => |it| it.init();
        SEND_DUEL_SETTINGS = 7 => |it| it.init();
        SEND_EXPERIENCE = 8 => |it| it.init();
        SEND_EXPERIENCE_TOGGLE = 9 => |it| it.init();
        SEND_BUBBLE = 10 => |it| it.init();
        SEND_BANK_OPEN = 11 => |it| it.init();
        SEND_SCENERY_HANDLER = 12 => |it| it.init();
        SEND_PRIVACY_SETTINGS = 13 => |it| it.init();
        SEND_SYSTEM_UPDATE = 14 => |it| it.init();
        SEND_INVENTORY = 15 => |it| it.init();
        SEND_ELIXIR = 16 => |it| it.init();
        SEND_APPEARANCE_SCREEN = 17 => |it| it.init();
        SEND_NPC_COORDS = 18 => |it| it.init();
        SEND_DEATH = 19 => |it| it.init();
        SEND_STOPSLEEP = 20 => |it| it.init();
        SEND_PRIVATE_MESSAGE_SENT = 21 => |it| it.init();
        SEND_BOX = 22 => |it| it.init();
        SEND_INVENTORY_UPDATEITEM = 23 => |it| it.init();
        SEND_BOUNDARY_HANDLER = 24 => |it| it.init();
        SEND_TRADE_WINDOW = 25 => |it| it.init();
        SEND_TRADE_OTHER_ITEMS = 26 => |it| it.init();
        SEND_EXPSHARED = 27 => |it| it.init();
        SEND_GROUND_ITEM_HANDLER = 28 => |it| it.init();
        SEND_SHOP_OPEN = 29 => |it| it.init();
        SEND_UPDATE_NPC = 30 => |it| it.init();
        SEND_FRIEND_LIST = 31 => |it| it.init();
        SEND_IGNORE_LIST = 32 => |it| it.init();
        SEND_INPUT_BOX = 33 => |it| it.init();
        SEND_ON_TUTORIAL = 34 => |it| it.init();
        SEND_CLAN = 35 => |it| it.init();
        SEND_CLAN_LIST = 36 => |it| it.init();
        SEND_CLAN_SETTINGS = 37 => |it| it.init();
        SEND_IRONMAN = 38 => |it| it.init();
        SEND_PARTY = 39 => |it| it.init();
        SEND_PARTY_LIST = 40 => |it| it.init();
        SEND_PARTY_SETTINGS = 41 => |it| it.init();
        SEND_FATIGUE = 42 => |it| it.init();
        SEND_ON_BLACK_HOLE = 43 => |it| it.init();
        SEND_SLEEPSCREEN = 44 => |it| it.init();
        SEND_KILL_ANNOUNCEMENT = 45 => |it| it.init();
        SEND_PRIVATE_MESSAGE = 46 => |it| it.init();
        SEND_INVENTORY_REMOVE_ITEM = 47 => |it| it.init();
        SEND_TRADE_CLOSE = 48 => |it| it.init();
        SEND_COMBAT_STYLE = 49 => |it| it.init();
        SEND_SERVER_MESSAGE = 50 => |it| it.init();
        SEND_AUCTION_PROGRESS = 51 => |it| it.init();
        SEND_FISHING_TRAWLER = 52 => |it| it.init();
        SEND_STATUS_PROGRESS_BAR = 53 => |it| it.init();
        SEND_BANK_PIN_INTERFACE = 54 => |it| it.init();
        SEND_ONLINE_LIST = 55 => |it| it.init();
        SEND_SHOP_CLOSE = 56 => |it| it.init();
        SEND_OPENPK_POINTS_TO_GP_RATIO = 57 => |it| it.init();
        SEND_NPC_KILLS = 58 => |it| it.init();
        SEND_OPENPK_POINTS = 59 => |it| it.init();
        SEND_FRIEND_UPDATE = 60 => |it| it.init();
        SEND_BANK_PRESET = 61 => |it| it.init();
        SEND_EQUIPMENT_STATS = 62 => |it| it.init();
        SEND_STATS = 63 => |it| it.init();
        SEND_STAT = 64 => |it| it.init();
        SEND_UPDATE_STAT = 65 => |it| it.init();
        SEND_TRADE_OTHER_ACCEPTED = 66 => |it| it.init();
        SEND_LOGOUT = 67 => |it| it.init();
        SEND_DUEL_CONFIRMWINDOW = 68 => |it| it.init();
        SEND_DUEL_WINDOW = 69 => |it| it.init();
        SEND_WELCOME_INFO = 70 => |it| it.init();
        SEND_CANT_LOGOUT = 71 => |it| it.init();
        SEND_28_BYTES_UNUSED = 72 => |it| it.init();
        SEND_PLAYER_COORDS = 73 => |it| it.init();
        SEND_SLEEPWORD_INCORRECT = 74 => |it| it.init();
        SEND_BANK_CLOSE = 75 => |it| it.init();
        SEND_PLAY_SOUND = 76 => |it| it.init();
        SEND_PRAYERS_ACTIVE = 77 => |it| it.init();
        SEND_DUEL_ACCEPTED = 78 => |it| it.init();
        SEND_REMOVE_WORLD_ENTITY = 79 => |it| it.init();
        SEND_APPEARANCE_KEEPALIVE = 80 => |it| it.init();
        SEND_BOX2 = 81 => |it| it.init();
        SEND_OPEN_RECOVERY = 82 => |it| it.init();
        SEND_DUEL_CLOSE = 83 => |it| it.init();
        SEND_OPEN_DETAILS = 84 => |it| it.init();
        SEND_UPDATE_PLAYERS = 85 => |it| it.init();
        SEND_UPDATE_PLAYERS_RETRO = 86 => |it| it.init();
        SEND_UPDATE_IGNORE_LIST_BECAUSE_NAME_CHANGE = 87 => |it| it.init();
        SEND_GAME_SETTINGS = 88 => |it| it.init();
        SEND_SLEEP_FATIGUE = 89 => |it| it.init();
        SEND_OPTIONS_MENU_OPEN = 90 => |it| it.init();
        SEND_BANK_UPDATE = 91 => |it| it.init();
        SEND_OPTIONS_MENU_CLOSE = 92 => |it| it.init();
        SEND_DUEL_OTHER_ACCEPTED = 93 => |it| it.init();
        SEND_EQUIPMENT = 94 => |it| it.init();
        SEND_EQUIPMENT_UPDATE = 95 => |it| it.init();
        SEND_REMOVE_WORLD_NPC = 96 => |it| it.init();
        SEND_REMOVE_WORLD_PLAYER = 97 => |it| it.init();
        RUNESCAPE_UPDATED = 98 => |it| it.init();
        SEND_YOPTIN = 99 => |it| it.init();
        SEND_INVENTORY_SIZE = 100 => |it| it.init();
        SEND_UNLOCKED_APPEARANCES = 101 => |it| it.init();
    }
}

impl OpcodeOut {
    pub fn init(&self) {
    }
}
