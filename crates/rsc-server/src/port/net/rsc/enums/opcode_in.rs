// Translated from com.openrsc.server.net.rsc.enums.OpcodeIn by tools/translate. Do not edit.

use crate::prelude::*;

java_enum! {
    pub OpcodeIn(OpcodeInFields) "com.openrsc.server.net.rsc.enums.OpcodeIn" [] {
    }
    constants {
        HEARTBEAT = 0 => |it| it.init();
        WALK_TO_ENTITY = 1 => |it| it.init();
        WALK_TO_POINT = 2 => |it| it.init();
        CONFIRM_LOGOUT = 3 => |it| it.init();
        LOGOUT = 4 => |it| it.init();
        BLINK = 5 => |it| it.init();
        COMBAT_STYLE_CHANGED = 6 => |it| it.init();
        QUESTION_DIALOG_ANSWER = 7 => |it| it.init();
        PLAYER_APPEARANCE_CHANGE = 8 => |it| it.init();
        SOCIAL_ADD_IGNORE = 9 => |it| it.init();
        SOCIAL_ADD_DELAYED_IGNORE = 10 => |it| it.init();
        SOCIAL_ADD_FRIEND = 11 => |it| it.init();
        SOCIAL_SEND_PRIVATE_MESSAGE = 12 => |it| it.init();
        SOCIAL_REMOVE_FRIEND = 13 => |it| it.init();
        SOCIAL_REMOVE_IGNORE = 14 => |it| it.init();
        DUEL_FIRST_SETTINGS_CHANGED = 15 => |it| it.init();
        DUEL_FIRST_ACCEPTED = 16 => |it| it.init();
        DUEL_DECLINED = 17 => |it| it.init();
        DUEL_OFFER_ITEM = 18 => |it| it.init();
        DUEL_SECOND_ACCEPTED = 19 => |it| it.init();
        INTERACT_WITH_BOUNDARY = 20 => |it| it.init();
        INTERACT_WITH_BOUNDARY2 = 21 => |it| it.init();
        CAST_ON_BOUNDARY = 22 => |it| it.init();
        USE_WITH_BOUNDARY = 23 => |it| it.init();
        NPC_TALK_TO = 24 => |it| it.init();
        NPC_COMMAND = 25 => |it| it.init();
        NPC_COMMAND2 = 26 => |it| it.init();
        NPC_ATTACK = 27 => |it| it.init();
        CAST_ON_NPC = 28 => |it| it.init();
        NPC_USE_ITEM = 29 => |it| it.init();
        PLAYER_CAST_PVP = 30 => |it| it.init();
        PLAYER_USE_ITEM = 31 => |it| it.init();
        PLAYER_ATTACK = 32 => |it| it.init();
        PLAYER_DUEL = 33 => |it| it.init();
        PLAYER_INIT_TRADE_REQUEST = 34 => |it| it.init();
        PLAYER_FOLLOW = 35 => |it| it.init();
        CAST_ON_GROUND_ITEM = 36 => |it| it.init();
        GROUND_ITEM_USE_ITEM = 37 => |it| it.init();
        GROUND_ITEM_TAKE = 38 => |it| it.init();
        CAST_ON_INVENTORY_ITEM = 39 => |it| it.init();
        ITEM_USE_ITEM = 40 => |it| it.init();
        ITEM_UNEQUIP_FROM_INVENTORY = 41 => |it| it.init();
        ITEM_EQUIP_FROM_INVENTORY = 42 => |it| it.init();
        ITEM_UNEQUIP_FROM_EQUIPMENT = 43 => |it| it.init();
        ITEM_EQUIP_FROM_BANK = 44 => |it| it.init();
        ITEM_REMOVE_TO_BANK = 45 => |it| it.init();
        ITEM_COMMAND = 46 => |it| it.init();
        ITEM_DROP = 47 => |it| it.init();
        CAST_ON_SELF = 48 => |it| it.init();
        CAST_ON_LAND = 49 => |it| it.init();
        OBJECT_COMMAND = 50 => |it| it.init();
        OBJECT_COMMAND2 = 51 => |it| it.init();
        CAST_ON_SCENERY = 52 => |it| it.init();
        USE_ITEM_ON_SCENERY = 53 => |it| it.init();
        SHOP_CLOSE = 54 => |it| it.init();
        SHOP_BUY = 55 => |it| it.init();
        SHOP_SELL = 56 => |it| it.init();
        PLAYER_ACCEPTED_INIT_TRADE_REQUEST = 57 => |it| it.init();
        PLAYER_DECLINED_TRADE = 58 => |it| it.init();
        PLAYER_ADDED_ITEMS_TO_TRADE_OFFER = 59 => |it| it.init();
        PLAYER_ACCEPTED_TRADE = 60 => |it| it.init();
        PRAYER_ACTIVATED = 61 => |it| it.init();
        PRAYER_DEACTIVATED = 62 => |it| it.init();
        GAME_SETTINGS_CHANGED = 63 => |it| it.init();
        CHAT_MESSAGE = 64 => |it| it.init();
        COMMAND = 65 => |it| it.init();
        PRIVACY_SETTINGS_CHANGED = 66 => |it| it.init();
        REPORT_ABUSE = 67 => |it| it.init();
        BANK_CLOSE = 68 => |it| it.init();
        BANK_WITHDRAW = 69 => |it| it.init();
        BANK_DEPOSIT = 70 => |it| it.init();
        BANK_DEPOSIT_ALL_FROM_INVENTORY = 71 => |it| it.init();
        BANK_DEPOSIT_ALL_FROM_EQUIPMENT = 72 => |it| it.init();
        BANK_SAVE_PRESET = 73 => |it| it.init();
        BANK_LOAD_PRESET = 74 => |it| it.init();
        INTERFACE_OPTIONS = 75 => |it| it.init();
        SLEEPWORD_ENTERED = 76 => |it| it.init();
        SKIP_TUTORIAL = 77 => |it| it.init();
        ON_BLACK_HOLE = 78 => |it| it.init();
        NPC_DEFINITION_REQUEST = 79 => |it| it.init();
        LOGIN = 80 => |it| it.init();
        RELOGIN = 81 => |it| it.init();
        REGISTER_ACCOUNT = 82 => |it| it.init();
        FORGOT_PASSWORD = 83 => |it| it.init();
        RECOVERY_ATTEMPT = 84 => |it| it.init();
        CHANGE_RECOVERY_REQUEST = 85 => |it| it.init();
        CHANGE_DETAILS_REQUEST = 86 => |it| it.init();
        CHANGE_PASS = 87 => |it| it.init();
        SET_RECOVERY = 88 => |it| it.init();
        SET_DETAILS = 89 => |it| it.init();
        CANCEL_RECOVERY_REQUEST = 90 => |it| it.init();
        SEND_DEBUG_INFO = 91 => |it| it.init();
        KNOWN_PLAYERS = 92 => |it| it.init();
    }
}

impl OpcodeIn {
    pub fn init(&self) {
    }
}
