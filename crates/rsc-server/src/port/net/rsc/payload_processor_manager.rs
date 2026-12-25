// Translated from com.openrsc.server.net.rsc.PayloadProcessorManager by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub PayloadProcessorManager(PayloadProcessorManagerFields): Obj, "com.openrsc.server.net.rsc.PayloadProcessorManager" [] {
    }
    methods {
    }
}

impl PayloadProcessorManager {
    #[allow(non_snake_case)]
    pub fn payloadProcessors() -> &'static Field<Map<OpcodeIn, PayloadProcessor>> {
        Self::class_init();
        static_field!(Map<OpcodeIn, PayloadProcessor> = Map::<OpcodeIn, PayloadProcessor>::new())
    }
    fn class_init() {
        once! {
            PayloadProcessorManager::bind(OpcodeIn::HEARTBEAT, Heartbeat::CLASS);
            PayloadProcessorManager::bind(OpcodeIn::WALK_TO_ENTITY, WalkRequest::CLASS);
            PayloadProcessorManager::bind(OpcodeIn::WALK_TO_POINT, WalkRequest::CLASS);
            PayloadProcessorManager::bind(OpcodeIn::INTERACT_WITH_BOUNDARY, GameObjectWallAction::CLASS);
            PayloadProcessorManager::bind(OpcodeIn::INTERACT_WITH_BOUNDARY2, GameObjectWallAction::CLASS);
            PayloadProcessorManager::bind(OpcodeIn::QUESTION_DIALOG_ANSWER, MenuReplyHandler::CLASS);
            PayloadProcessorManager::bind(OpcodeIn::PLAYER_APPEARANCE_CHANGE, PlayerAppearanceUpdater::CLASS);
            PayloadProcessorManager::bind(OpcodeIn::OBJECT_COMMAND, GameObjectAction::CLASS);
            PayloadProcessorManager::bind(OpcodeIn::OBJECT_COMMAND2, GameObjectAction::CLASS);
            PayloadProcessorManager::bind(OpcodeIn::LOGOUT, LogoutRequest::CLASS);
            PayloadProcessorManager::bind(OpcodeIn::CONFIRM_LOGOUT, Logout::CLASS);
            PayloadProcessorManager::bind(OpcodeIn::COMMAND, CommandHandler::CLASS);
            PayloadProcessorManager::bind(OpcodeIn::CHAT_MESSAGE, ChatHandler::CLASS);
            PayloadProcessorManager::bind(OpcodeIn::PRAYER_ACTIVATED, PrayerHandler::CLASS);
            PayloadProcessorManager::bind(OpcodeIn::PRAYER_DEACTIVATED, PrayerHandler::CLASS);
            PayloadProcessorManager::bind(OpcodeIn::NPC_TALK_TO, NpcTalkTo::CLASS);
            PayloadProcessorManager::bind(OpcodeIn::NPC_ATTACK, AttackHandler::CLASS);
            PayloadProcessorManager::bind(OpcodeIn::CAST_ON_SELF, SpellHandler::CLASS);
            PayloadProcessorManager::bind(OpcodeIn::PLAYER_CAST_PVP, SpellHandler::CLASS);
            PayloadProcessorManager::bind(OpcodeIn::PLAYER_USE_ITEM, ItemUseOnPlayer::CLASS);
            PayloadProcessorManager::bind(OpcodeIn::CAST_ON_NPC, SpellHandler::CLASS);
            PayloadProcessorManager::bind(OpcodeIn::CAST_ON_INVENTORY_ITEM, SpellHandler::CLASS);
            PayloadProcessorManager::bind(OpcodeIn::CAST_ON_BOUNDARY, SpellHandler::CLASS);
            PayloadProcessorManager::bind(OpcodeIn::CAST_ON_SCENERY, SpellHandler::CLASS);
            PayloadProcessorManager::bind(OpcodeIn::CAST_ON_GROUND_ITEM, SpellHandler::CLASS);
            PayloadProcessorManager::bind(OpcodeIn::CAST_ON_LAND, SpellHandler::CLASS);
            PayloadProcessorManager::bind(OpcodeIn::PLAYER_ATTACK, AttackHandler::CLASS);
            PayloadProcessorManager::bind(OpcodeIn::PLAYER_FOLLOW, PlayerFollowRequest::CLASS);
            PayloadProcessorManager::bind(OpcodeIn::GROUND_ITEM_USE_ITEM, ItemUseOnGroundItem::CLASS);
            PayloadProcessorManager::bind(OpcodeIn::ITEM_USE_ITEM, ItemUseOnItem::CLASS);
            PayloadProcessorManager::bind(OpcodeIn::NPC_USE_ITEM, ItemUseOnNpc::CLASS);
            PayloadProcessorManager::bind(OpcodeIn::ITEM_COMMAND, ItemActionHandler::CLASS);
            PayloadProcessorManager::bind(OpcodeIn::USE_ITEM_ON_SCENERY, ItemUseOnObject::CLASS);
            PayloadProcessorManager::bind(OpcodeIn::USE_WITH_BOUNDARY, ItemUseOnObject::CLASS);
            PayloadProcessorManager::bind(OpcodeIn::GROUND_ITEM_TAKE, GroundItemTake::CLASS);
            PayloadProcessorManager::bind(OpcodeIn::SHOP_BUY, InterfaceShopHandler::CLASS);
            PayloadProcessorManager::bind(OpcodeIn::SHOP_SELL, InterfaceShopHandler::CLASS);
            PayloadProcessorManager::bind(OpcodeIn::SHOP_CLOSE, InterfaceShopHandler::CLASS);
            PayloadProcessorManager::bind(OpcodeIn::ITEM_DROP, ItemDropHandler::CLASS);
            PayloadProcessorManager::bind(OpcodeIn::NPC_COMMAND, NpcCommand::CLASS);
            PayloadProcessorManager::bind(OpcodeIn::NPC_COMMAND2, NpcCommand::CLASS);
            PayloadProcessorManager::bind(OpcodeIn::ITEM_EQUIP_FROM_INVENTORY, ItemEquip::CLASS);
            PayloadProcessorManager::bind(OpcodeIn::ITEM_UNEQUIP_FROM_INVENTORY, ItemUnequip::CLASS);
            PayloadProcessorManager::bind(OpcodeIn::ITEM_UNEQUIP_FROM_EQUIPMENT, ItemUnequip::CLASS);
            PayloadProcessorManager::bind(OpcodeIn::ITEM_EQUIP_FROM_BANK, ItemEquip::CLASS);
            PayloadProcessorManager::bind(OpcodeIn::ITEM_REMOVE_TO_BANK, ItemUnequip::CLASS);
            PayloadProcessorManager::bind(OpcodeIn::GAME_SETTINGS_CHANGED, GameSettingHandler::CLASS);
            PayloadProcessorManager::bind(OpcodeIn::PRIVACY_SETTINGS_CHANGED, PrivacySettingHandler::CLASS);
            PayloadProcessorManager::bind(OpcodeIn::PLAYER_DUEL, PlayerDuelHandler::CLASS);
            PayloadProcessorManager::bind(OpcodeIn::DUEL_FIRST_SETTINGS_CHANGED, PlayerDuelHandler::CLASS);
            PayloadProcessorManager::bind(OpcodeIn::DUEL_FIRST_ACCEPTED, PlayerDuelHandler::CLASS);
            PayloadProcessorManager::bind(OpcodeIn::DUEL_DECLINED, PlayerDuelHandler::CLASS);
            PayloadProcessorManager::bind(OpcodeIn::DUEL_OFFER_ITEM, PlayerDuelHandler::CLASS);
            PayloadProcessorManager::bind(OpcodeIn::DUEL_SECOND_ACCEPTED, PlayerDuelHandler::CLASS);
            PayloadProcessorManager::bind(OpcodeIn::SOCIAL_ADD_FRIEND, FriendHandler::CLASS);
            PayloadProcessorManager::bind(OpcodeIn::SOCIAL_REMOVE_FRIEND, FriendHandler::CLASS);
            PayloadProcessorManager::bind(OpcodeIn::SOCIAL_ADD_IGNORE, FriendHandler::CLASS);
            PayloadProcessorManager::bind(OpcodeIn::SOCIAL_REMOVE_IGNORE, FriendHandler::CLASS);
            PayloadProcessorManager::bind(OpcodeIn::SOCIAL_SEND_PRIVATE_MESSAGE, FriendHandler::CLASS);
            PayloadProcessorManager::bind(OpcodeIn::SOCIAL_ADD_DELAYED_IGNORE, FriendHandler::CLASS);
            PayloadProcessorManager::bind(OpcodeIn::REPORT_ABUSE, ReportHandler::CLASS);
            PayloadProcessorManager::bind(OpcodeIn::BANK_CLOSE, BankHandler::CLASS);
            PayloadProcessorManager::bind(OpcodeIn::BANK_WITHDRAW, BankHandler::CLASS);
            PayloadProcessorManager::bind(OpcodeIn::BANK_DEPOSIT, BankHandler::CLASS);
            PayloadProcessorManager::bind(OpcodeIn::BANK_DEPOSIT_ALL_FROM_INVENTORY, BankHandler::CLASS);
            PayloadProcessorManager::bind(OpcodeIn::BANK_DEPOSIT_ALL_FROM_EQUIPMENT, BankHandler::CLASS);
            PayloadProcessorManager::bind(OpcodeIn::BANK_SAVE_PRESET, BankHandler::CLASS);
            PayloadProcessorManager::bind(OpcodeIn::BANK_LOAD_PRESET, BankHandler::CLASS);
            PayloadProcessorManager::bind(OpcodeIn::INTERFACE_OPTIONS, InterfaceOptionHandler::CLASS);
            PayloadProcessorManager::bind(OpcodeIn::BLINK, BlinkHandler::CLASS);
            PayloadProcessorManager::bind(OpcodeIn::CHANGE_PASS, SecuritySettingsHandler::CLASS);
            PayloadProcessorManager::bind(OpcodeIn::CANCEL_RECOVERY_REQUEST, SecuritySettingsHandler::CLASS);
            PayloadProcessorManager::bind(OpcodeIn::CHANGE_RECOVERY_REQUEST, SecuritySettingsHandler::CLASS);
            PayloadProcessorManager::bind(OpcodeIn::CHANGE_DETAILS_REQUEST, SecuritySettingsHandler::CLASS);
            PayloadProcessorManager::bind(OpcodeIn::SET_RECOVERY, SecuritySettingsHandler::CLASS);
            PayloadProcessorManager::bind(OpcodeIn::SET_DETAILS, SecuritySettingsHandler::CLASS);
            PayloadProcessorManager::bind(OpcodeIn::PLAYER_INIT_TRADE_REQUEST, PlayerTradeHandler::CLASS);
            PayloadProcessorManager::bind(OpcodeIn::PLAYER_ACCEPTED_INIT_TRADE_REQUEST, PlayerTradeHandler::CLASS);
            PayloadProcessorManager::bind(OpcodeIn::PLAYER_ACCEPTED_TRADE, PlayerTradeHandler::CLASS);
            PayloadProcessorManager::bind(OpcodeIn::PLAYER_DECLINED_TRADE, PlayerTradeHandler::CLASS);
            PayloadProcessorManager::bind(OpcodeIn::PLAYER_ADDED_ITEMS_TO_TRADE_OFFER, PlayerTradeHandler::CLASS);
            PayloadProcessorManager::bind(OpcodeIn::SLEEPWORD_ENTERED, SleepHandler::CLASS);
            PayloadProcessorManager::bind(OpcodeIn::SKIP_TUTORIAL, TutorialHandler::CLASS);
            PayloadProcessorManager::bind(OpcodeIn::ON_BLACK_HOLE, BlackHoleHandler::CLASS);
            PayloadProcessorManager::bind(OpcodeIn::COMBAT_STYLE_CHANGED, CombatStyleHandler::CLASS);
            PayloadProcessorManager::bind(OpcodeIn::SEND_DEBUG_INFO, ClientDebugHandler::CLASS);
            PayloadProcessorManager::bind(OpcodeIn::KNOWN_PLAYERS, KnownPlayersHandler::CLASS);
        }
    }
    pub fn bind(opcode: OpcodeIn, clazz: ClassRef) {
        let mut clazz_object: Object = null();
        let result1: Result<Flow<()>, Throwable> = attempt(|| {
            clazz_object = clazz.get_constructor().new_instance();
            if clazz_object.is::<PayloadProcessor>() {
                let payload_processor: PayloadProcessor = clazz_object.cast::<PayloadProcessor>();
                PayloadProcessorManager::payloadProcessors().get().put(&opcode, &payload_processor);
            } else {
                throw(Throwable::new("Exception", &s("bind(opcode, class) not instance of PayloadProcessor").obj().text()));
            }
            Flow::Next
        });
        match result1 {
            Ok(Flow::Next) => {}
            Ok(_) => unreachable!(),
            Err(thrown) => {
                {
                    let e = thrown;
                }
            }
        }
    }
    pub fn processed(payload: &AbstractStruct, player: &Player) -> bool {
        process_payload(payload, player)
    }
    pub fn check_if_should_cancel_menu(player: &Player, opcode: OpcodeIn) {
        if !OpcodeIn::QUESTION_DIALOG_ANSWER.equals(&opcode) && !OpcodeIn::HEARTBEAT.equals(&opcode) && !OpcodeIn::KNOWN_PLAYERS.equals(&opcode) && !OpcodeIn::CHAT_MESSAGE.equals(&opcode) && !OpcodeIn::SOCIAL_SEND_PRIVATE_MESSAGE.equals(&opcode) && !OpcodeIn::COMBAT_STYLE_CHANGED.equals(&opcode) && !OpcodeIn::GAME_SETTINGS_CHANGED.equals(&opcode) && !OpcodeIn::PRIVACY_SETTINGS_CHANGED.equals(&opcode) {
            player.cancel_menu_handler();
        }
    }
    pub fn get(opcode: OpcodeIn) -> PayloadProcessor {
        return PayloadProcessorManager::payloadProcessors().get().get(&opcode);
    }
}
