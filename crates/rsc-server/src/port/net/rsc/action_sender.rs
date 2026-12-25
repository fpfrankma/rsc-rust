// Translated from com.openrsc.server.net.rsc.ActionSender by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub ActionSender(ActionSenderFields): Obj, "com.openrsc.server.net.rsc.ActionSender" [] {
    }
    methods {
    }
}

impl ActionSender {
    pub fn get_generator(player: &Player) -> PayloadGenerator {
        let mut generator: PayloadGenerator = null();
        generator = Payload203Generator::new().up();
        return generator.clone();
    }
    pub fn try_finalize_and_send_packet(opcode: OpcodeOut, payload: &AbstractStruct, player: &Player) {
        payload.set_opcode(&opcode.obj());
        let result1: Result<Flow<()>, Throwable> = attempt(|| {
            let p: Packet = ActionSender::get_generator(player).generate(payload, player);
            if !p.is_null() {
                player.write(&p);
            }
            Flow::Next
        });
        match result1 {
            Ok(Flow::Next) => {}
            Ok(_) => unreachable!(),
            Err(thrown) => {
                if thrown.is_a("GameNetworkException") {
                    let gne = thrown;
                    let mut username: Str = null();
                    let mut client_version: Str = null();
                    if !player.is_null() {
                        username = player.get_username();
                        client_version = Str::format(&s("%d"), &arr!([Object::from(203_i32)]));
                    } else {
                        username = s("<null>");
                        client_version = s("<unknown>");
                    }
                } else { throw(thrown) }
            }
        }
    }
    pub fn is_retro_client(player: &Player) -> bool {
        return false;
    }
    pub fn get_privacy_setting_value(player: &Player, setting: i32, from_authentic: bool) -> i32 {
        if from_authentic {
            return if (player.get_settings().get_privacy_setting(setting, false) as i32) != PlayerSettingsBlockingMode::None.id() { 1 } else { 0 };
        } else {
            return player.get_settings().get_privacy_setting(setting, true) as i32;
        }
        unreachable!()
    }
    pub fn hide_bank(player: &Player) {
        let struct_: OutgoingNoPayloadStruct = OutgoingNoPayloadStruct::new();
        ActionSender::try_finalize_and_send_packet(OpcodeOut::SEND_BANK_CLOSE, &struct_, player);
    }
    pub fn hide_menu(player: &Player) {
        let struct_: OutgoingNoPayloadStruct = OutgoingNoPayloadStruct::new();
        ActionSender::try_finalize_and_send_packet(OpcodeOut::SEND_OPTIONS_MENU_CLOSE, &struct_, player);
    }
    pub fn hide_shop(player: &Player) {
        let struct_: OutgoingNoPayloadStruct = OutgoingNoPayloadStruct::new();
        ActionSender::try_finalize_and_send_packet(OpcodeOut::SEND_SHOP_CLOSE, &struct_, player);
    }
    pub fn send_box(player: &Player, message: &Str, big: bool) {
        let struct_: MessageBoxStruct = MessageBoxStruct::new();
        struct_.f().message.set(message.clone());
        let opcode: OpcodeOut = if big { OpcodeOut::SEND_BOX } else { OpcodeOut::SEND_BOX2 };
        ActionSender::try_finalize_and_send_packet(opcode, &struct_, player);
    }
    pub fn send_appearance_screen(player: &Player) {
        player.set_changing_appearance(true);
        PlayerService::update_unlocked_player_skins(player);
        let struct_: OutgoingNoPayloadStruct = OutgoingNoPayloadStruct::new();
        ActionSender::try_finalize_and_send_packet(OpcodeOut::SEND_APPEARANCE_SCREEN, &struct_, player);
    }
    pub fn send_recovery_screen(player: &Player) {
        player.set_changing_recovery(true);
        let struct_: OutgoingNoPayloadStruct = OutgoingNoPayloadStruct::new();
        ActionSender::try_finalize_and_send_packet(OpcodeOut::SEND_OPEN_RECOVERY, &struct_, player);
    }
    pub fn send_details_screen(player: &Player) {
        player.set_changing_details(true);
        let struct_: OutgoingNoPayloadStruct = OutgoingNoPayloadStruct::new();
        ActionSender::try_finalize_and_send_packet(OpcodeOut::SEND_OPEN_DETAILS, &struct_, player);
    }
    pub fn send_player_on_tutorial(player: &Player) {
        let struct_: PlayerOnTutorialStruct = PlayerOnTutorialStruct::new();
        struct_.f().on_tutorial.set(if player.get_location().on_tutorial_island() { 1 } else { 0 });
        ActionSender::try_finalize_and_send_packet(OpcodeOut::SEND_ON_TUTORIAL, &struct_, player);
    }
    pub fn send_player_on_black_hole(player: &Player) {
        let struct_: PlayerOnBlackHoleStruct = PlayerOnBlackHoleStruct::new();
        struct_.f().on_black_hole.set(if player.get_location().on_black_hole() { 1 } else { 0 });
        ActionSender::try_finalize_and_send_packet(OpcodeOut::SEND_ON_BLACK_HOLE, &struct_, player);
    }
    pub fn send_cant_logout(player: &Player) {
        let struct_: OutgoingNoPayloadStruct = OutgoingNoPayloadStruct::new();
        ActionSender::try_finalize_and_send_packet(OpcodeOut::SEND_CANT_LOGOUT, &struct_, player);
    }
    pub fn send_combat_style(player: &Player) {
        let struct_: OutgoingCombatStyleStruct = OutgoingCombatStyleStruct::new();
        struct_.f().combat_style.set(player.get_combat_style());
        ActionSender::try_finalize_and_send_packet(OpcodeOut::SEND_COMBAT_STYLE, &struct_, player);
    }
    pub fn send_died(player: &Player) {
        ActionSender::hide_bank(player);
        let struct_: OutgoingNoPayloadStruct = OutgoingNoPayloadStruct::new();
        ActionSender::try_finalize_and_send_packet(OpcodeOut::SEND_DEATH, &struct_, player);
    }
    pub fn send_duel_confirm_screen(player: &Player) {
        let with: Player = player.get_duel().get_duel_recipient();
        if with.is_null() {
            return;
        }
        let struct_: DuelConfirmStruct = DuelConfirmStruct::new();
        struct_.f().target_player.set(with.get_username());
        let mut staked_size: i32 = 0;
        let mut i: i32 = 0;
        {
            staked_size = with.get_duel().get_duel_offer().get_items().size();
            struct_.f().opponent_duel_count.set(staked_size);
            struct_.f().opponent_catalog_i_ds.set(Array::<i32>::new(staked_size));
            struct_.f().opponent_amounts.set(Array::<i32>::new(staked_size));
            i = 0;
            for item in with.get_duel().get_duel_offer().get_items().each() {
                struct_.f().opponent_catalog_i_ds.get().set(i, item.get_catalog_id());
                if item.get_noted() {
                    let item_name: Str = item.get_def(&player.get_world()).get_name();
                    player.player_server_message(MessageType::QUEST, &Str::format(&s("@ran@Please Confirm: @whi@Other player is staking @gre@%d @yel@%s"), &arr!([item.get_amount().obj(), item_name.obj()])));
                }
                if !struct_.f().opponent_noted.get().is_null() {
                    struct_.f().opponent_noted.get().set(i, if item.get_noted() { 1 } else { 0 });
                }
                struct_.f().opponent_amounts.get().set(i, item.get_amount());
                i += 1;
            }
        }
        {
            staked_size = player.get_duel().get_duel_offer().get_items().size();
            struct_.f().my_count.set(staked_size);
            struct_.f().my_catalog_i_ds.set(Array::<i32>::new(staked_size));
            struct_.f().my_amounts.set(Array::<i32>::new(staked_size));
            i = 0;
            for item in player.get_duel().get_duel_offer().get_items().each() {
                struct_.f().my_catalog_i_ds.get().set(i, item.get_catalog_id());
                if !struct_.f().my_noted.get().is_null() {
                    struct_.f().my_noted.get().set(i, if item.get_noted() { 1 } else { 0 });
                }
                struct_.f().my_amounts.get().set(i, item.get_amount());
                i += 1;
            }
        }
        struct_.f().disallow_retreat.set(if player.get_duel().get_duel_setting(0) { 1 } else { 0 });
        struct_.f().disallow_magic.set(if player.get_duel().get_duel_setting(1) { 1 } else { 0 });
        struct_.f().disallow_prayer.set(if player.get_duel().get_duel_setting(2) { 1 } else { 0 });
        struct_.f().disallow_weapons.set(if player.get_duel().get_duel_setting(3) { 1 } else { 0 });
        ActionSender::try_finalize_and_send_packet(OpcodeOut::SEND_DUEL_CONFIRMWINDOW, &struct_, player);
    }
    pub fn send_own_duel_accept_update(player: &Player) {
        let with: Player = player.get_duel().get_duel_recipient();
        if with.is_null() {
            return;
        }
        let struct_: DuelAcceptStruct = DuelAcceptStruct::new();
        struct_.f().accepted.set(if player.get_duel().is_duel_accepted() { 1 } else { 0 });
        ActionSender::try_finalize_and_send_packet(OpcodeOut::SEND_DUEL_ACCEPTED, &struct_, player);
    }
    pub fn send_opponent_duel_accept_update(player: &Player) {
        let with: Player = player.get_duel().get_duel_recipient();
        if with.is_null() {
            return;
        }
        let struct_: DuelAcceptStruct = DuelAcceptStruct::new();
        struct_.f().accepted.set(if with.get_duel().is_duel_accepted() { 1 } else { 0 });
        ActionSender::try_finalize_and_send_packet(OpcodeOut::SEND_DUEL_OTHER_ACCEPTED, &struct_, player);
    }
    pub fn send_duel_opponent_items(player: &Player) {
        let with: Player = player.get_duel().get_duel_recipient();
        if with.is_null() {
            return;
        }
        let items: List<Item> = with.get_duel().get_duel_offer().get_items();
        {
            let struct_: DuelStakeStruct = DuelStakeStruct::new();
            let staked_size: i32 = items.size();
            struct_.f().count.set(staked_size);
            struct_.f().catalog_i_ds.set(Array::<i32>::new(staked_size));
            struct_.f().amounts.set(Array::<i32>::new(staked_size));
            let mut i: i32 = 0;
            for item in items.each() {
                struct_.f().catalog_i_ds.get().set(i, item.get_safe_item_id(player));
                if item.get_noted() {
                    let item_name: Str = item.get_def(&player.get_world()).get_name();
                    player.player_server_message(MessageType::QUEST, &Str::format(&s("@whi@Other player is staking @gre@%d @yel@%s"), &arr!([item.get_amount().obj(), item_name.obj()])));
                }
                if !struct_.f().noted.get().is_null() {
                    struct_.f().noted.get().set(i, if item.get_noted() { 1 } else { 0 });
                }
                struct_.f().amounts.get().set(i, item.get_amount());
                i += 1;
            }
            ActionSender::try_finalize_and_send_packet(OpcodeOut::SEND_DUEL_OPPONENTS_ITEMS, &struct_, player);
        }
    }
    pub fn send_duel_setting_update(player: &Player) {
        let struct_: DuelSettingsStruct = DuelSettingsStruct::new();
        struct_.f().disallow_retreat.set(if player.get_duel().get_duel_setting(0) { 1 } else { 0 });
        struct_.f().disallow_magic.set(if player.get_duel().get_duel_setting(1) { 1 } else { 0 });
        struct_.f().disallow_prayer.set(if player.get_duel().get_duel_setting(2) { 1 } else { 0 });
        struct_.f().disallow_weapons.set(if player.get_duel().get_duel_setting(3) { 1 } else { 0 });
        ActionSender::try_finalize_and_send_packet(OpcodeOut::SEND_DUEL_SETTINGS, &struct_, player);
    }
    pub fn send_duel_window_close(player: &Player) {
        let struct_: OutgoingNoPayloadStruct = OutgoingNoPayloadStruct::new();
        ActionSender::try_finalize_and_send_packet(OpcodeOut::SEND_DUEL_CLOSE, &struct_, player);
    }
    pub fn send_duel_window_open(player: &Player) {
        let with: Player = player.get_duel().get_duel_recipient();
        if with.is_null() {
            return;
        }
        let struct_: DuelShowWindowStruct = DuelShowWindowStruct::new();
        struct_.f().server_index.set(with.get_index());
        ActionSender::try_finalize_and_send_packet(OpcodeOut::SEND_DUEL_WINDOW, &struct_, player);
    }
    pub fn send_enter_sleep(player: &Player) {
        player.set_sleeping(true);
        let struct_: SleepScreenStruct = SleepScreenStruct::new();
        struct_.f().image.set(CaptchaGenerator::generate_captcha(player));
        ActionSender::try_finalize_and_send_packet(OpcodeOut::SEND_SLEEPSCREEN, &struct_, player);
    }
    pub fn send_equipment_stats(player: &Player) {
        ActionSender::send_equipment_stats_2(player, -1);
    }
    pub fn send_equipment_stats_2(player: &Player, slot: i32) {
        let struct_: EquipmentStatsStruct = EquipmentStatsStruct::new();
        struct_.f().armour_points.set(player.get_armour_points());
        struct_.f().weapon_aim_points.set(player.get_weapon_aim_points());
        struct_.f().weapon_power_points.set(player.get_weapon_power_points());
        struct_.f().magic_points.set(player.get_magic_points());
        struct_.f().prayer_points.set(player.get_prayer_points());
        struct_.f().hiding_points.set(player.get_hiding_points());
        ActionSender::try_finalize_and_send_packet(OpcodeOut::SEND_EQUIPMENT_STATS, &struct_, player);
    }
    pub fn send_fatigue(player: &Player) {
        let struct_: FatigueStruct = FatigueStruct::new();
        struct_.f().server_fatigue.set(player.get_fatigue());
        ActionSender::try_finalize_and_send_packet(OpcodeOut::SEND_FATIGUE, &struct_, player);
    }
    pub fn send_npc_kills(player: &Player) {
        let struct_: MobKillsStruct = MobKillsStruct::new();
        struct_.f().total_count.set(player.get_npc_kills());
        struct_.f().recent_npc_id.set(player.get_last_npc_killed_id());
        struct_.f().recent_npc_kills.set(player.get_recent_npc_kills());
        ActionSender::try_finalize_and_send_packet(OpcodeOut::SEND_NPC_KILLS, &struct_, player);
    }
    pub fn send_points(player: &Player) {
        let struct_: PointsStruct = PointsStruct::new();
        struct_.f().amount.set(player.get_open_pk_points());
        ActionSender::try_finalize_and_send_packet(OpcodeOut::SEND_OPENPK_POINTS, &struct_, player);
    }
    pub fn send_sleep_fatigue(player: &Player, fatigue: i32) {
        let struct_: FatigueStruct = FatigueStruct::new();
        struct_.f().server_fatigue.set(fatigue);
        ActionSender::try_finalize_and_send_packet(OpcodeOut::SEND_SLEEP_FATIGUE, &struct_, player);
    }
    pub fn send_friend_list(player: &Player) {
        {
            let same_world: i32 = 255;
            let struct_: FriendListStruct = FriendListStruct::new();
            let mut list_size: i32 = player.get_social().get_friend_list().size();
            if player.get_block_global_friend().unwrap() {
                list_size -= 1;
            }
            let mut i: i32 = 0;
            struct_.f().list_size.set(list_size);
            struct_.f().name.set(Array::<Str>::new(list_size));
            struct_.f().former_name.set(Array::<Str>::new(list_size));
            struct_.f().online_status.set(Array::<i32>::new(list_size));
            struct_.f().world_number.set(Array::<i32>::new(list_size));
            for entry in player.get_social().get_friend_list().entry_set().each() {
                let username_hash: i64 = entry.get_key().unwrap();
                let mut username: Str = DataConversions::hash_to_username(username_hash);
                let mut online_status: i32 = 0;
                struct_.f().world_number.get().set(i, 0);
                if username_hash == -9223372036854775808 {
                    if player.get_block_global_friend().unwrap() {
                        continue;
                    }
                    online_status = 6;
                    username = s("Global$");
                    struct_.f().world_number.get().set(i, same_world);
                } else if !player.get_world().get_player_long(username_hash).is_null() && player.get_world().get_player_long(username_hash).is_logged_in() {
                    online_status = ActionSender::get_player_online_status(player, username_hash);
                    let result1: Result<Flow<()>, Throwable> = attempt(|| {
                        if online_status == 6 {
                            struct_.f().world_number.get().set(i, same_world);
                        } else if online_status != 0 {
                            struct_.f().world_number.get().set(i, player.get_world().get_player_long(username_hash).get_world().get_server().get_config().f().world_number.get());
                        }
                        Flow::Next
                    });
                    match result1 {
                        Ok(Flow::Next) => {}
                        Ok(_) => unreachable!(),
                        Err(thrown) => {
                            {
                                let e = thrown;
                                struct_.f().world_number.get().set(i, same_world);
                            }
                        }
                    }
                }
                struct_.f().name.get().set(i, username.clone());
                struct_.f().former_name.get().set(i, player.get_social().get_friend_list_former_names().get_or_default(&Some(username_hash), &s("")));
                struct_.f().online_status.get().set(i, online_status);
                i += 1;
            }
            ActionSender::try_finalize_and_send_packet(OpcodeOut::SEND_FRIEND_LIST, &struct_, player);
        }
    }
    pub fn get_player_online_status(player: &Player, friend_hash: i64) -> i32 {
        let mut online_status: i32 = 0;
        let other_player: Player = player.get_world().get_player_long(friend_hash);
        let block_all: bool = (other_player.get_settings().get_privacy_setting(PlayerSettings::PRIVACY_BLOCK_PRIVATE_MESSAGES, false) as i32) == PlayerSettingsBlockingMode::All.id();
        let block_none: bool = (other_player.get_settings().get_privacy_setting(PlayerSettings::PRIVACY_BLOCK_PRIVATE_MESSAGES, false) as i32) == PlayerSettingsBlockingMode::None.id();
        if block_none || other_player.get_social().is_friends_with(player.get_username_hash()) && !block_all || player.is_mod() {
            online_status |= 4 | 2;
        }
        return online_status;
    }
    pub fn send_friend_update(player: &Player, username_hash: i64, username: &Str, former_name: &Str) {
        ActionSender::send_friend_update_6(player, username_hash, username, false, former_name, false);
    }
    pub fn send_friend_update_6(player: &Player, username_hash: i64, username: &Str, name_change_event: bool, former_name: &Str, case_sensitivity_reports_former_name: bool) {
        let mut username = username.clone();
        let struct_: FriendUpdateStruct = FriendUpdateStruct::new();
        let mut online_status: i32 = 0;
        struct_.f().world_number.set(0);
        let same_world: i32 = 255;
        if username_hash == -9223372036854775808 {
            if player.get_block_global_friend().unwrap() {
                return;
            }
            online_status = 6;
            username = s("Global$");
            struct_.f().world_number.set(same_world);
        } else if !player.get_world().get_player_long(username_hash).is_null() && player.get_world().get_player_long(username_hash).is_logged_in() {
            online_status = ActionSender::get_player_online_status(player, username_hash);
            let result1: Result<Flow<()>, Throwable> = attempt(|| {
                if online_status == 6 {
                    struct_.f().world_number.set(same_world);
                } else if online_status != 0 {
                    struct_.f().world_number.set(player.get_world().get_player_long(username_hash).get_world().get_server().get_config().f().world_number.get());
                }
                Flow::Next
            });
            match result1 {
                Ok(Flow::Next) => {}
                Ok(_) => unreachable!(),
                Err(thrown) => {
                    {
                        let e = thrown;
                        struct_.f().world_number.set(same_world);
                    }
                }
            }
        }
        struct_.f().name.set(username.clone());
        if case_sensitivity_reports_former_name {
            struct_.f().former_name.set(if former_name.equals(&username) { s("") } else { former_name.clone() });
        } else {
            struct_.f().former_name.set(if former_name.equals_ignore_case(&username) { s("") } else { former_name.clone() });
        }
        struct_.f().online_status.set(if name_change_event { online_status | 1 } else { online_status });
        struct_.f().world_name.set(if online_status & 4 != 0 { player.get_config().f().server_name.get() } else { s("") });
        ActionSender::try_finalize_and_send_packet(OpcodeOut::SEND_FRIEND_UPDATE, &struct_, player);
    }
    pub fn send_game_settings(player: &Player) {
        let struct_: GameSettingsStruct = GameSettingsStruct::new();
        struct_.f().camera_mode_auto.set(if player.get_settings().get_game_setting(PlayerSettings::GAME_SETTING_AUTO_CAMERA) { 1 } else { 0 });
        struct_.f().mouse_button_one.set(if player.get_settings().get_game_setting(PlayerSettings::GAME_SETTING_MOUSE_BUTTONS) { 1 } else { 0 });
        struct_.f().sound_disabled.set(if player.get_settings().get_game_setting(PlayerSettings::GAME_SETTING_SOUND_EFFECTS) { 1 } else { 0 });
        struct_.f().player_killer.set(player.get_pk_mode());
        struct_.f().pk_changes_left.set(player.get_pk_changes());
        let custom_options: List<Option<i32>> = List::<Option<i32>>::new();
        struct_.f().custom_options.set(custom_options.clone());
        ActionSender::try_finalize_and_send_packet(OpcodeOut::SEND_GAME_SETTINGS, &struct_, player);
    }
    pub fn update_friend_list_because_name_change(player_to_update: &Player, old_friend_name: &Str, new_friend_name: &Str) {
        ActionSender::send_friend_update_6(player_to_update, DataConversions::username_to_hash(new_friend_name), new_friend_name, true, old_friend_name, true);
        player_to_update.message(&cat!("@whi@Your friend @red@\"", old_friend_name, "\"@whi@ was renamed to @cya@\"", new_friend_name, "\""));
    }
    pub fn send_update_ignore_because_of_name_change(player: &Player, username: &Str, former_name: &Str, update_existing: bool) {
        let struct_: IgnoreListStruct = IgnoreListStruct::new();
        struct_.f().name.set(Array::<Str>::new(1));
        struct_.f().former_name.set(Array::<Str>::new(1));
        struct_.f().name.get().set(0, username.clone());
        struct_.f().former_name.get().set(0, former_name.clone());
        struct_.f().update_existing.set(update_existing);
        ActionSender::try_finalize_and_send_packet(OpcodeOut::SEND_UPDATE_IGNORE_LIST_BECAUSE_NAME_CHANGE, &struct_, player);
        player.message(&cat!("@red@\"", former_name, "\"@whi@ on your ignore list was renamed to @red@\"", username, "\""));
    }
    pub fn send_ignore_list(player: &Player) {
        let struct_: IgnoreListStruct = IgnoreListStruct::new();
        let list_size: i32 = player.get_social().get_ignore_list().size();
        let mut i: i32 = 0;
        struct_.f().list_size.set(list_size);
        struct_.f().name.set(Array::<Str>::new(list_size));
        struct_.f().former_name.set(Array::<Str>::new(list_size));
        for username_hash in player.get_social().get_ignore_list().each() {
            let username_hash: i64 = username_hash.unwrap();
            let username: Str = DataConversions::hash_to_username(username_hash);
            struct_.f().name.get().set(i, username.clone());
            struct_.f().former_name.get().set(i, DataConversions::hash_to_username(player.get_social().get_ignore_list_former_names().get(&Some(username_hash)).unwrap()));
            if struct_.f().former_name.get().at(i).equals_ignore_case(&struct_.f().name.get().at(i)) {
                struct_.f().former_name.get().set(i, s(""));
            }
            i += 1;
        }
        ActionSender::try_finalize_and_send_packet(OpcodeOut::SEND_IGNORE_LIST, &struct_, player);
    }
    pub fn send_incorrect_sleepword(player: &Player) {
        let struct_: OutgoingNoPayloadStruct = OutgoingNoPayloadStruct::new();
        ActionSender::try_finalize_and_send_packet(OpcodeOut::SEND_SLEEPWORD_INCORRECT, &struct_, player);
    }
    pub fn send_inventory(player: &Player) {
        if player.is_null() {
            return;
        }
        let struct_: InventoryStruct = InventoryStruct::new();
        let mut inventory_size: i32 = 0;
        let mut i: i32 = 0;
        {
            inventory_size = player.get_carried_items().get_inventory().get_items().size();
            struct_.f().inventory_size.set(inventory_size);
            struct_.f().wielded.set(Array::<i32>::new(inventory_size));
            struct_.f().catalog_i_ds.set(Array::<i32>::new(inventory_size));
            struct_.f().amount.set(Array::<i32>::new(inventory_size));
            struct_.f().noted.set(Array::<i32>::new(inventory_size));
            i = 0;
            for item in player.get_carried_items().get_inventory().get_items().each() {
                struct_.f().wielded.get().set(i, if item.is_wielded() { 1 } else { 0 });
                struct_.f().catalog_i_ds.get().set(i, item.get_safe_item_id(player));
                struct_.f().noted.get().set(i, if item.get_noted() { 1 } else { 0 });
                if item.get_def(&player.get_world()).is_stackable() || item.get_noted() {
                    struct_.f().amount.get().set(i, ActionSender::displayable_stack(player, item.get_amount()));
                }
                i += 1;
            }
        }
        ActionSender::try_finalize_and_send_packet(OpcodeOut::SEND_INVENTORY, &struct_, player);
    }
    pub fn send_equipment(player: &Player) {
        if player.is_null() {
            return;
        }
        return;
    }
    pub fn send_login_box(player: &Player) {
        let struct_: WelcomeInfoStruct = WelcomeInfoStruct::new();
        struct_.f().last_ip.set(player.get_last_ip());
        struct_.f().days_since_login.set(player.get_days_since_last_login());
        let currently: i64 = Calendar::get_instance().get_time_in_millis() / ((1000 * 86400) as i64);
        let recovery_not_set: bool = (player.get_days_since_last_recovery_change_request() as i64) - currently == 0;
        struct_.f().days_since_recovery_change.set(if recovery_not_set { -1 } else { player.get_days_since_last_recovery_change_request() });
        struct_.f().unread_messages.set(0);
        ActionSender::try_finalize_and_send_packet(OpcodeOut::SEND_WELCOME_INFO, &struct_, player);
    }
    pub fn send_logout_request_confirm(player: &Player) {
        let mut p: Packet = null();
        let mut struct_: AbstractStruct = null();
        {
            let np_struct: OutgoingNoPayloadStruct = OutgoingNoPayloadStruct::new();
            np_struct.set_opcode(&OpcodeOut::SEND_LOGOUT_REQUEST_CONFIRM.obj());
            struct_ = np_struct.up();
        }
        p = ActionSender::get_generator(player).generate(&struct_, player);
        if !p.is_null() {
            player.get_channel().write_and_flush(&p.obj()).add_listener(&ChannelFutureListener::CLOSE);
        } else {
            player.get_channel().close();
        }
    }
    pub fn send_quest_info(player: &Player) {
        let struct_: QuestInfoStruct = QuestInfoStruct::new();
        let quests: List<QuestInterface> = player.get_world().get_quests();
        struct_.f().is_update.set(0);
        let number_quests: i32 = quests.size();
        struct_.f().number_of_quests.set(number_quests);
        struct_.f().quest_id.set(Array::<i32>::new(number_quests));
        struct_.f().quest_stage.set(Array::<i32>::new(number_quests));
        struct_.f().quest_name.set(Array::<Str>::new(number_quests));
        struct_.f().quest_completed.set(Array::<i32>::new(number_quests));
        let mut i: i32 = 0;
        for q in quests.each() {
            struct_.f().quest_id.get().set(i, q.get_quest_id());
            struct_.f().quest_stage.get().set(i, player.get_quest_stage_questinterface(&q));
            struct_.f().quest_name.get().set(i, q.get_quest_name());
            struct_.f().quest_completed.get().set(q.get_quest_id(), if player.get_quest_stage_questinterface(&q) < 0 { 1 } else { 0 });
            i += 1;
        }
        ActionSender::try_finalize_and_send_packet(OpcodeOut::SEND_QUESTS, &struct_, player);
    }
    pub fn send_quest_info_3(player: &Player, quest_id: i32, stage: i32) {
        if stage < 0 {
            ActionSender::send_quest_info(player);
        }
    }
    pub fn send_menu(player: &Player, options: &Array<Str>) {
        let struct_: OutgoingMenuOptionStruct = OutgoingMenuOptionStruct::new();
        let num_options: i32 = options.len();
        struct_.f().num_options.set(num_options);
        struct_.f().option_texts.set(Array::<Str>::new(num_options));
        for i in 0..num_options {
            struct_.f().option_texts.get().set(i, options.at(i));
        }
        if num_options > 5 {
            player.player_server_message(MessageType::QUEST, &s("@red@There is a bug in the server which prevented you from seeing all options."));
            player.player_server_message(MessageType::QUEST, &s("@ran@Please report this! @whi@You are missing these options:"));
            for i in 5..num_options {
                player.player_server_message(MessageType::QUEST, &cat!("@ora@", i + 1, ") @whi@", options.at(i)));
            }
        }
        ActionSender::try_finalize_and_send_packet(OpcodeOut::SEND_OPTIONS_MENU_OPEN, &struct_, player);
    }
    pub fn send_message(player: &Player, message: &Str) {
        ActionSender::send_message_6(player, &null(), MessageType::GAME, message, 0, &null());
    }
    pub fn send_player_server_message(player: &Player, type_: MessageType, message: &Str) {
        ActionSender::send_message_6(player, &null(), type_, message, 0, &null());
    }
    pub fn send_message_6(player: &Player, sender: &Player, type_: MessageType, message: &Str, icon_sprite: i32, color_string: &Str) {
        let struct_: MessageStruct = MessageStruct::new();
        struct_.f().icon_sprite.set(icon_sprite);
        struct_.f().message_type_rs_id.set(type_.get_rs_id());
        let mut info_contained: i8 = 0;
        if !sender.is_null() {
            info_contained = ((info_contained as i32) + (1)) as i8;
        }
        if !color_string.is_null() && !color_string.equals(&s("")) {
            info_contained = ((info_contained as i32) + (2)) as i8;
        }
        struct_.f().info_contained.set(info_contained as i32);
        if type_ == MessageType::QUEST {
            struct_.f().message.set(cat!("@que@", message));
        } else {
            struct_.f().message.set(message.clone());
        }
        struct_.f().sender_name.set(if !sender.is_null() { sender.get_username() } else { s("") });
        struct_.f().color_string.set(color_string.clone());
        ActionSender::try_finalize_and_send_packet(OpcodeOut::SEND_SERVER_MESSAGE, &struct_, player);
    }
    pub fn send_prayers(player: &Player, activated_prayers: &Array<bool>) {
        let struct_: PrayersActiveStruct = PrayersActiveStruct::new();
        let num_prayers: i32 = activated_prayers.len();
        struct_.f().prayer_active.set(Array::<i32>::new(num_prayers));
        let mut i: i32 = 0;
        for prayer_active in activated_prayers.each() {
            struct_.f().prayer_active.get().set(i, if prayer_active { 1 } else { 0 });
            i += 1;
        }
        ActionSender::try_finalize_and_send_packet(OpcodeOut::SEND_PRAYERS_ACTIVE, &struct_, player);
    }
    pub fn send_privacy_settings(player: &Player) {
        let struct_: OutgoingPrivacySettingsStruct = OutgoingPrivacySettingsStruct::new();
        let from_authentic: bool = true;
        struct_.f().block_chat.set(ActionSender::get_privacy_setting_value(player, PlayerSettings::PRIVACY_BLOCK_CHAT_MESSAGES, from_authentic));
        struct_.f().block_private.set(ActionSender::get_privacy_setting_value(player, PlayerSettings::PRIVACY_BLOCK_PRIVATE_MESSAGES, from_authentic));
        struct_.f().block_trade.set(ActionSender::get_privacy_setting_value(player, PlayerSettings::PRIVACY_BLOCK_TRADE_REQUESTS, from_authentic));
        struct_.f().block_duel.set(ActionSender::get_privacy_setting_value(player, PlayerSettings::PRIVACY_BLOCK_DUEL_REQUESTS, from_authentic));
        struct_.f().hide_status.set(ActionSender::get_privacy_setting_value(player, PlayerSettings::PRIVACY_HIDE_ONLINE_STATUS, from_authentic));
        ActionSender::try_finalize_and_send_packet(OpcodeOut::SEND_PRIVACY_SETTINGS, &struct_, player);
    }
    pub fn send_private_message_received(player: &Player, sender: &Player, message: &Str, is_global: bool) {
        if is_global && player.get_block_global_friend().unwrap() {
            return;
        }
        let struct_: PrivateMessageStruct = PrivateMessageStruct::new();
        struct_.f().total_sent_messages.set(sender.get_world().get_server().increment_private_messages_sent());
        struct_.f().world_number.set(sender.get_world().get_server().get_config().f().world_number.get());
        struct_.f().message.set(message.clone());
        if !is_global {
            struct_.f().player_name.set({ let given: Str = sender.get_username(); struct_.f().former_name.set(given.clone()); given });
        } else {
            if ActionSender::is_retro_client(player) {
                struct_.f().player_name.set({ let given: Str = s("Global"); struct_.f().former_name.set(given.clone()); given });
                struct_.f().message.set(cat!("@ora@[@gre@", sender.get_username(), "@ora@]:@cya@ ", message));
            } else {
                struct_.f().player_name.set({ let given: Str = cat!("Global$", sender.get_username()); struct_.f().former_name.set(given.clone()); given });
            }
        }
        struct_.f().icon_sprite.set(sender.get_icon());
        ActionSender::try_finalize_and_send_packet(OpcodeOut::SEND_PRIVATE_MESSAGE, &struct_, player);
    }
    pub fn send_private_message_sent(player: &Player, username_hash: i64, message: &Str, is_global: bool) {
        let struct_: PrivateMessageStruct = PrivateMessageStruct::new();
        struct_.f().player_name.set(if !is_global { DataConversions::hash_to_username(username_hash) } else { s("Global$") });
        struct_.f().message.set(message.clone());
        ActionSender::try_finalize_and_send_packet(OpcodeOut::SEND_PRIVATE_MESSAGE_SENT, &struct_, player);
    }
    pub fn send_remove_item(player: &Player, slot: i32) {
        if ActionSender::is_retro_client(player) {
            ActionSender::send_inventory(player);
        } else {
            let struct_: InventoryUpdateStruct = InventoryUpdateStruct::new();
            struct_.f().slot.set(slot);
            ActionSender::try_finalize_and_send_packet(OpcodeOut::SEND_INVENTORY_REMOVE_ITEM, &struct_, player);
        }
    }
    pub fn send_sound(player: &Player, sound_name: &Str) {
        if !player.get_world().get_server().get_config().f().member_world.get() {
            return;
        }
        let struct_: PlaySoundStruct = PlaySoundStruct::new();
        struct_.f().sound_name.set(sound_name.clone());
        ActionSender::try_finalize_and_send_packet(OpcodeOut::SEND_PLAY_SOUND, &struct_, player);
    }
    pub fn send_stat(player: &Player, stat: i32) {
        let struct_: StatUpdateStruct = StatUpdateStruct::new();
        struct_.f().stat_id.set(stat);
        struct_.f().current_level.set(player.get_skills().get_level(stat));
        struct_.f().max_level.set(player.get_skills().get_max_stat(stat));
        struct_.f().experience.set(player.get_skills().get_experience(stat));
        ActionSender::try_finalize_and_send_packet(OpcodeOut::SEND_STAT, &struct_, player);
    }
    pub fn send_experience(player: &Player, stat: i32) {
        let struct_: ExperienceStruct = ExperienceStruct::new();
        struct_.f().stat_id.set(stat);
        struct_.f().experience.set(player.get_skills().get_experience(stat));
        ActionSender::try_finalize_and_send_packet(OpcodeOut::SEND_EXPERIENCE, &struct_, player);
    }
    pub fn send_stats(player: &Player) {
        let struct_: StatInfoStruct = StatInfoStruct::new();
        let mut i: i32 = 0;
        for lvl in player.get_skills().get_levels().each() {
            match player.get_world().get_server().get_constants().get_skills().get_skill_name(i).str() {
                "Attack" => {
                    struct_.f().current_attack.set(lvl);
                }
                "Defense" => {
                    struct_.f().current_defense.set(lvl);
                }
                "Strength" => {
                    struct_.f().current_strength.set(lvl);
                }
                "Hits" => {
                    struct_.f().current_hits.set(lvl);
                }
                "Ranged" => {
                    struct_.f().current_ranged.set(lvl);
                }
                "PrayGood" => {
                    struct_.f().current_pray_good.set(lvl);
                }
                "PrayEvil" => {
                    struct_.f().current_pray_evil.set(lvl);
                }
                "Prayer" => {
                    struct_.f().current_prayer.set(lvl);
                }
                "GoodMagic" => {
                    struct_.f().current_good_magic.set(lvl);
                }
                "EvilMagic" => {
                    struct_.f().current_evil_magic.set(lvl);
                }
                "Magic" => {
                    struct_.f().current_magic.set(lvl);
                }
                "Cooking" => {
                    struct_.f().current_cooking.set(lvl);
                }
                "Woodcut" | "Woodcutting" => {
                    struct_.f().current_woodcutting.set(lvl);
                }
                "Fletching" => {
                    struct_.f().current_fletching.set(lvl);
                }
                "Fishing" => {
                    struct_.f().current_fishing.set(lvl);
                }
                "Firemaking" => {
                    struct_.f().current_firemaking.set(lvl);
                }
                "Crafting" => {
                    struct_.f().current_crafting.set(lvl);
                }
                "Smithing" => {
                    struct_.f().current_smithing.set(lvl);
                }
                "Mining" => {
                    struct_.f().current_mining.set(lvl);
                }
                "Herblaw" => {
                    struct_.f().current_herblaw.set(lvl);
                }
                "Agility" => {
                    struct_.f().current_agility.set(lvl);
                }
                "Thieving" => {
                    struct_.f().current_thieving.set(lvl);
                }
                "Runecraft" => {
                    struct_.f().current_runecrafting.set(lvl);
                }
                "Harvesting" => {
                    struct_.f().current_harvesting.set(lvl);
                }
                "Influence" => {
                    struct_.f().current_influence.set(lvl);
                }
                "Tailoring" => {
                    struct_.f().current_tailoring.set(lvl);
                }
                _ => {}
            }
            i += 1;
        }
        i = 0;
        for lvl in player.get_skills().get_max_stats().each() {
            match player.get_world().get_server().get_constants().get_skills().get_skill_name(i).str() {
                "Attack" => {
                    struct_.f().max_attack.set(lvl);
                }
                "Defense" => {
                    struct_.f().max_defense.set(lvl);
                }
                "Strength" => {
                    struct_.f().max_strength.set(lvl);
                }
                "Hits" => {
                    struct_.f().max_hits.set(lvl);
                }
                "Ranged" => {
                    struct_.f().max_ranged.set(lvl);
                }
                "PrayGood" => {
                    struct_.f().max_pray_good.set(lvl);
                }
                "PrayEvil" => {
                    struct_.f().max_pray_evil.set(lvl);
                }
                "Prayer" => {
                    struct_.f().max_prayer.set(lvl);
                }
                "GoodMagic" => {
                    struct_.f().max_good_magic.set(lvl);
                }
                "EvilMagic" => {
                    struct_.f().max_evil_magic.set(lvl);
                }
                "Magic" => {
                    struct_.f().max_magic.set(lvl);
                }
                "Cooking" => {
                    struct_.f().max_cooking.set(lvl);
                }
                "Woodcut" | "Woodcutting" => {
                    struct_.f().max_woodcutting.set(lvl);
                }
                "Fletching" => {
                    struct_.f().max_fletching.set(lvl);
                }
                "Fishing" => {
                    struct_.f().max_fishing.set(lvl);
                }
                "Firemaking" => {
                    struct_.f().max_firemaking.set(lvl);
                }
                "Crafting" => {
                    struct_.f().max_crafting.set(lvl);
                }
                "Smithing" => {
                    struct_.f().max_smithing.set(lvl);
                }
                "Mining" => {
                    struct_.f().max_mining.set(lvl);
                }
                "Herblaw" => {
                    struct_.f().max_herblaw.set(lvl);
                }
                "Agility" => {
                    struct_.f().max_agility.set(lvl);
                }
                "Thieving" => {
                    struct_.f().max_thieving.set(lvl);
                }
                "Runecraft" => {
                    struct_.f().max_runecrafting.set(lvl);
                }
                "Harvesting" => {
                    struct_.f().max_harvesting.set(lvl);
                }
                "Influence" => {
                    struct_.f().max_influence.set(lvl);
                }
                "Tailoring" => {
                    struct_.f().max_tailoring.set(lvl);
                }
                _ => {}
            }
            i += 1;
        }
        i = 0;
        for exp in player.get_skills().get_experiences().each() {
            match player.get_world().get_server().get_constants().get_skills().get_skill_name(i).str() {
                "Attack" => {
                    struct_.f().experience_attack.set(exp);
                }
                "Defense" => {
                    struct_.f().experience_defense.set(exp);
                }
                "Strength" => {
                    struct_.f().experience_strength.set(exp);
                }
                "Hits" => {
                    struct_.f().experience_hits.set(exp);
                }
                "Ranged" => {
                    struct_.f().experience_ranged.set(exp);
                }
                "PrayGood" => {
                    struct_.f().experience_pray_good.set(exp);
                }
                "PrayEvil" => {
                    struct_.f().experience_pray_evil.set(exp);
                }
                "Prayer" => {
                    struct_.f().experience_prayer.set(exp);
                }
                "GoodMagic" => {
                    struct_.f().experience_good_magic.set(exp);
                }
                "EvilMagic" => {
                    struct_.f().experience_evil_magic.set(exp);
                }
                "Magic" => {
                    struct_.f().experience_magic.set(exp);
                }
                "Cooking" => {
                    struct_.f().experience_cooking.set(exp);
                }
                "Woodcut" | "Woodcutting" => {
                    struct_.f().experience_woodcutting.set(exp);
                }
                "Fletching" => {
                    struct_.f().experience_fletching.set(exp);
                }
                "Fishing" => {
                    struct_.f().experience_fishing.set(exp);
                }
                "Firemaking" => {
                    struct_.f().experience_firemaking.set(exp);
                }
                "Crafting" => {
                    struct_.f().experience_crafting.set(exp);
                }
                "Smithing" => {
                    struct_.f().experience_smithing.set(exp);
                }
                "Mining" => {
                    struct_.f().experience_mining.set(exp);
                }
                "Herblaw" => {
                    struct_.f().experience_herblaw.set(exp);
                }
                "Agility" => {
                    struct_.f().experience_agility.set(exp);
                }
                "Thieving" => {
                    struct_.f().experience_thieving.set(exp);
                }
                "Runecraft" => {
                    struct_.f().experience_runecrafting.set(exp);
                }
                "Harvesting" => {
                    struct_.f().experience_harvesting.set(exp);
                }
                "Influence" => {
                    struct_.f().experience_influence.set(exp);
                }
                "Tailoring" => {
                    struct_.f().experience_tailoring.set(exp);
                }
                _ => {}
            }
            i += 1;
        }
        let quest_points: i32 = player.get_quest_points();
        struct_.f().quest_points.set(quest_points);
        struct_.f().has_pray_drain.set(true);
        struct_.f().use_influence.set(false);
        let computed_influence: i32 = DataConversions::quest_points_to_influence(quest_points, 99);
        struct_.f().computed_influence.set(computed_influence);
        struct_.f().computed_experience_influence.set(player.get_skills().experience_for_level(computed_influence));
        ActionSender::try_finalize_and_send_packet(OpcodeOut::SEND_STATS, &struct_, player);
    }
    pub fn send_tele_bubble(player: &Player, x: i32, y: i32, grab: bool) {
        let struct_: TeleBubbleStruct = TeleBubbleStruct::new();
        struct_.f().is_grab.set(if grab { 1 } else { 0 });
        struct_.f().local_point.set(Point::new(x - player.get_x(), y - player.get_y()));
        ActionSender::try_finalize_and_send_packet(OpcodeOut::SEND_BUBBLE, &struct_, player);
    }
    pub fn send_second_trade_screen(player: &Player) {
        let with: Player = player.get_trade().get_trade_recipient();
        if with.is_null() {
            return;
        }
        let mut both_players_support_all_items: bool = true;
        let mut unhandled_item_id: i32 = 0;
        let struct_: TradeConfirmStruct = TradeConfirmStruct::new();
        struct_.f().target_player.set(with.get_username());
        let mut traded_size: i32 = 0;
        let mut i: i32 = 0;
        traded_size = with.get_trade().get_trade_offer().get_items().size();
        struct_.f().opponent_trade_count.set(traded_size);
        struct_.f().opponent_catalog_i_ds.set(Array::<i32>::new(traded_size));
        struct_.f().opponent_amounts.set(Array::<i32>::new(traded_size));
        i = 0;
        for item in with.get_trade().get_trade_offer().get_items().each() {
            struct_.f().opponent_catalog_i_ds.get().set(i, item.get_catalog_id());
            if item.get_noted() {
                let item_name: Str = item.get_def(&player.get_world()).get_name();
                player.player_server_message(MessageType::QUEST, &Str::format(&s("@ran@Please Confirm: @whi@Other player is offering @gre@%d @yel@%s"), &arr!([item.get_amount().obj(), item_name.obj()])));
            }
            if !struct_.f().opponent_noted.get().is_null() {
                struct_.f().opponent_noted.get().set(i, if item.get_noted() { 1 } else { 0 });
            }
            struct_.f().opponent_amounts.get().set(i, item.get_amount());
            i += 1;
        }
        traded_size = player.get_trade().get_trade_offer().get_items().size();
        struct_.f().my_count.set(traded_size);
        struct_.f().my_catalog_i_ds.set(Array::<i32>::new(traded_size));
        struct_.f().my_amounts.set(Array::<i32>::new(traded_size));
        i = 0;
        for item in player.get_trade().get_trade_offer().get_items().each() {
            struct_.f().my_catalog_i_ds.get().set(i, item.get_catalog_id());
            if item.get_catalog_id() > player.get_client_limitations().f().max_item_id.get() || item.get_catalog_id() > with.get_client_limitations().f().max_item_id.get() {
                both_players_support_all_items = false;
                unhandled_item_id = item.get_catalog_id();
                break;
            }
            if !struct_.f().my_noted.get().is_null() {
                struct_.f().my_noted.get().set(i, if item.get_noted() { 1 } else { 0 });
            }
            struct_.f().my_amounts.get().set(i, item.get_amount());
            i += 1;
        }
        if both_players_support_all_items {
            ActionSender::try_finalize_and_send_packet(OpcodeOut::SEND_TRADE_OPEN_CONFIRM, &struct_, player);
        } else {
            ActionSender::send_message(player, &Str::format(&s("At least one player cannot handle item ID %s"), &arr!([unhandled_item_id.obj()])));
            ActionSender::send_message(&with, &Str::format(&s("At least one player cannot handle item ID %s"), &arr!([unhandled_item_id.obj()])));
            player.get_trade().set_trade_active(false);
            with.get_trade().set_trade_active(false);
            ActionSender::send_trade_window_close(player);
            ActionSender::send_trade_window_close(&with);
        }
    }
    pub fn send_trade_accept_update(player: &Player) {
        let with: Player = player.get_trade().get_trade_recipient();
        if with.is_null() {
            return;
        }
        let struct_: TradeAcceptStruct = TradeAcceptStruct::new();
        struct_.f().accepted.set(if with.get_trade().is_trade_accepted() { 1 } else { 0 });
        ActionSender::try_finalize_and_send_packet(OpcodeOut::SEND_TRADE_OTHER_ACCEPTED, &struct_, player);
    }
    pub fn send_own_trade_accept_update(player: &Player) {
        let with: Player = player.get_trade().get_trade_recipient();
        if with.is_null() {
            return;
        }
        let struct_: TradeAcceptStruct = TradeAcceptStruct::new();
        struct_.f().accepted.set(if player.get_trade().is_trade_accepted() { 1 } else { 0 });
        ActionSender::try_finalize_and_send_packet(OpcodeOut::SEND_TRADE_ACCEPTED, &struct_, player);
    }
    pub fn send_trade_items(player: &Player) {
        let with: Player = player.get_trade().get_trade_recipient();
        if with.is_null() {
            return;
        }
        let struct_: TradeTransactionStruct = TradeTransactionStruct::new();
        let mut items: List<Item> = with.get_trade().get_trade_offer().get_items();
        let mut traded_size: i32 = 0;
        let mut i: i32 = 0;
        {
            traded_size = items.size();
            struct_.f().opponent_trade_count.set(traded_size);
            struct_.f().opponent_catalog_i_ds.set(Array::<i32>::new(traded_size));
            struct_.f().opponent_amounts.set(Array::<i32>::new(traded_size));
            i = 0;
            for item in items.each() {
                struct_.f().opponent_catalog_i_ds.get().set(i, item.get_safe_item_id(player));
                if item.get_noted() {
                    let item_name: Str = item.get_def(&player.get_world()).get_name();
                    player.player_server_message(MessageType::QUEST, &Str::format(&s("@whi@Other player offered @gre@%d @yel@%s"), &arr!([item.get_amount().obj(), item_name.obj()])));
                }
                if !struct_.f().opponent_noted.get().is_null() {
                    struct_.f().opponent_noted.get().set(i, if item.get_noted() { 1 } else { 0 });
                }
                struct_.f().opponent_amounts.get().set(i, item.get_amount());
                i += 1;
            }
        }
        items = player.get_trade().get_trade_offer().get_items();
        {
            traded_size = items.size();
            struct_.f().my_count.set(traded_size);
            struct_.f().my_catalog_i_ds.set(Array::<i32>::new(traded_size));
            struct_.f().my_amounts.set(Array::<i32>::new(traded_size));
            i = 0;
            for item in items.each() {
                struct_.f().my_catalog_i_ds.get().set(i, item.get_catalog_id());
                if !struct_.f().my_noted.get().is_null() {
                    struct_.f().my_noted.get().set(i, if item.get_noted() { 1 } else { 0 });
                }
                struct_.f().my_amounts.get().set(i, item.get_amount());
                i += 1;
            }
        }
        ActionSender::try_finalize_and_send_packet(OpcodeOut::SEND_TRADE_OTHER_ITEMS, &struct_, player);
    }
    pub fn send_trade_window_close(player: &Player) {
        let struct_: OutgoingNoPayloadStruct = OutgoingNoPayloadStruct::new();
        ActionSender::try_finalize_and_send_packet(OpcodeOut::SEND_TRADE_CLOSE, &struct_, player);
    }
    pub fn send_trade_window_open(player: &Player) {
        let with: Player = player.get_trade().get_trade_recipient();
        if with.is_null() {
            return;
        }
        let struct_: TradeShowWindowStruct = TradeShowWindowStruct::new();
        struct_.f().server_index.set(with.get_index());
        ActionSender::try_finalize_and_send_packet(OpcodeOut::SEND_TRADE_WINDOW, &struct_, player);
    }
    pub fn send_inventory_update_item(player: &Player, slot: i32) {
        if ActionSender::is_retro_client(player) {
            ActionSender::send_inventory(player);
        } else {
            let struct_: InventoryUpdateStruct = InventoryUpdateStruct::new();
            struct_.f().slot.set(slot);
            let item: Item = player.get_carried_items().get_inventory().get(slot);
            if !item.is_null() {
                struct_.f().catalog_id.set(item.get_safe_item_id(player));
                struct_.f().wielded.set(if item.is_wielded() { 1 } else { 0 });
                struct_.f().noted.set(if item.get_noted() { 1 } else { 0 });
                struct_.f().amount.set(if item.get_def(&player.get_world()).is_stackable() || item.get_noted() { ActionSender::displayable_stack(player, item.get_amount()) } else { 0 });
            } else {
                struct_.f().catalog_id.set(0);
                struct_.f().wielded.set(0);
                struct_.f().amount.set(0);
            }
            ActionSender::try_finalize_and_send_packet(OpcodeOut::SEND_INVENTORY_UPDATEITEM, &struct_, player);
        }
    }
    pub fn displayable_stack(player: &Player, amount: i32) -> i32 {
        let maxstack: i32 = i32::MAX;
        return i32::min(amount, maxstack);
    }
    pub fn send_wake_up(player: &Player, success: bool, silent: bool) {
        if !silent {
            if success {
                player.handle_wakeup();
                ActionSender::send_message(player, &s("You wake up - feeling refreshed"));
            } else {
                ActionSender::send_message(player, &s("You are unexpectedly awoken! You still feel tired"));
            }
        }
        player.set_sleeping(false);
        let struct_: OutgoingNoPayloadStruct = OutgoingNoPayloadStruct::new();
        ActionSender::try_finalize_and_send_packet(OpcodeOut::SEND_STOPSLEEP, &struct_, player);
    }
    pub fn send_world_info(player: &Player) {
        let struct_: WorldInfoStruct = WorldInfoStruct::new();
        struct_.f().server_index.set(player.get_index());
        struct_.f().plane_width.set(2304);
        struct_.f().plane_height.set(1776);
        struct_.f().plane_floor.set(Formulae::get_height_point(&player.get_location()));
        struct_.f().distance_between_floors.set(944);
        ActionSender::try_finalize_and_send_packet(OpcodeOut::SEND_WORLD_INFO, &struct_, player);
    }
    pub fn show_bank(player: &Player) {
        let items_in_bank: i32 = player.get_bank().size();
        if player.get_world().get_server().get_config().f().member_world.get() && items_in_bank > 192 || !player.get_world().get_server().get_config().f().member_world.get() && items_in_bank > 48 {
            ActionSender::send_message(player, &s("Warning: Unable to display all items in bank!"));
        }
        if items_in_bank > 192 - 48 && player.get_world().get_max_bank_size() > 192 {
            ActionSender::send_message(player, &s("Warning: Bank is unauthentically large. Deposited items may not be visible to be withdrawn!"));
        }
        let struct_: OutgoingBankStruct = OutgoingBankStruct::new();
        struct_.f().items_stored_size.set(items_in_bank);
        struct_.f().max_bank_size.set(player.get_world().get_max_bank_size());
        struct_.f().catalog_i_ds.set(Array::<i32>::new(items_in_bank));
        struct_.f().amount.set(Array::<i32>::new(items_in_bank));
        {
            let mut i: i32 = 0;
            for item in player.get_bank().get_items().each() {
                struct_.f().catalog_i_ds.get().set(i, item.get_safe_item_id(player));
                struct_.f().amount.get().set(i, item.get_amount());
                i += 1;
            }
        }
        ActionSender::try_finalize_and_send_packet(OpcodeOut::SEND_BANK_OPEN, &struct_, player);
    }
    pub fn show_shop(player: &Player, shop: &Shop) {
        let struct_: OutgoingShopStruct = OutgoingShopStruct::new();
        let player_max_id: i32 = player.get_client_limitations().f().max_item_id.get();
        let world_max_id: i32 = 1289;
        let max_id: i32 = if Integer::compare_unsigned(player_max_id, world_max_id) <= 0 { player_max_id } else { world_max_id };
        let shop_size: i32 = shop.get_filtered_size(max_id);
        struct_.f().items_stock_size.set(shop_size);
        struct_.f().is_general_store.set(if shop.is_general() { 1 } else { 0 });
        struct_.f().sell_modifier.set(shop.get_sell_modifier());
        struct_.f().buy_modifier.set(shop.get_buy_modifier());
        struct_.f().stock_sensitivity.set(shop.get_price_modifier());
        struct_.f().catalog_i_ds.set(Array::<i32>::new(shop_size));
        struct_.f().amount.set(Array::<i32>::new(shop_size));
        struct_.f().base_amount.set(Array::<i32>::new(shop_size));
        struct_.f().price.set(Array::<i32>::new(shop_size));
        let mut idx: i32 = 0;
        {
            let mut i: i32 = 0;
            while i < shop.get_shop_size() {
                'step1: {
                    let item: Item = shop.get_shop_item(i);
                    if max_id > ItemId::NOTHING.id() && item.get_catalog_id() > max_id {
                        break 'step1;
                    }
                    struct_.f().catalog_i_ds.get().set(idx, item.get_safe_item_id(player));
                    struct_.f().amount.get().set(idx, item.get_amount());
                    struct_.f().base_amount.get().set(idx, shop.get_stock(item.get_catalog_id()));
                    struct_.f().price.get().set(idx, 0);
                    idx += 1;
                }
                i += 1;
            }
        }
        ActionSender::try_finalize_and_send_packet(OpcodeOut::SEND_SHOP_OPEN, &struct_, player);
    }
    pub fn send_elixir_timer(player: &Player, seconds: i32) {
        return;
    }
    pub fn update_bank_item(player: &Player, slot: i32, new_id: &Item, amount: i32) {
        let struct_: BankUpdateStruct = BankUpdateStruct::new();
        struct_.f().slot.set(slot);
        struct_.f().catalog_id.set(new_id.get_catalog_id());
        struct_.f().amount.set(amount);
        ActionSender::try_finalize_and_send_packet(OpcodeOut::SEND_BANK_UPDATE, &struct_, player);
        let send_whole_bank: bool = false;
    }
    pub fn send_remove_progress_bar(player: &Player) {
        let struct_: ProgressBarStruct = ProgressBarStruct::new();
        struct_.f().interface_id.set(2);
        ActionSender::try_finalize_and_send_packet(OpcodeOut::SEND_STATUS_PROGRESS_BAR, &struct_, player);
    }
    pub fn send_progress_bar(player: &Player, delay: i32, repeat_for: i32) {
        let struct_: ProgressBarStruct = ProgressBarStruct::new();
        struct_.f().interface_id.set(1);
        struct_.f().delay.set(delay);
        struct_.f().times_repeat.set(repeat_for);
        ActionSender::try_finalize_and_send_packet(OpcodeOut::SEND_STATUS_PROGRESS_BAR, &struct_, player);
    }
    pub fn send_update_progress_bar(player: &Player, repeat_for: i32) {
        let struct_: ProgressBarStruct = ProgressBarStruct::new();
        struct_.f().interface_id.set(3);
        struct_.f().times_repeat.set(repeat_for);
        ActionSender::try_finalize_and_send_packet(OpcodeOut::SEND_STATUS_PROGRESS_BAR, &struct_, player);
    }
    pub fn send_login(player: &Player) {
        let result1: Result<Flow<()>, Throwable> = attempt(|| {
            if player.get_world().register_player(player) {
                ActionSender::send_privacy_settings(player);
                ActionSender::send_message_6(player, &null(), MessageType::QUEST, &cat!("Welcome to ", player.get_config().f().server_name.get(), "!"), 0, &null());
                if HolidayDropEvent::is_occurring(player) {
                    ActionSender::send_message_6(player, &null(), MessageType::QUEST, &s("@mag@There is a Holiday Drop Event going on now! Type @gre@::drop@mag@ for more information."), 0, &null());
                }
                ActionSender::send_game_settings(player);
                ActionSender::send_world_info(player);
                ActionSender::send_quest_info(player);
                ActionSender::send_player_on_tutorial(player);
                ActionSender::send_login_box(player);
                ActionSender::send_player_on_black_hole(player);
                ActionSender::send_unlocked_appearances(player);
                let player_in_tutorial_landing: bool = player.get_location().in_tutorial_landing();
                if player.get_last_login() == 0_i64 {
                    player.get_cache().store(&s("tutorial_appearance"), Some(false));
                    ActionSender::send_appearance_screen(player);
                    for item_id in player.get_world().get_server().get_constants().f().starter_items.get().each() {
                        let i: Item = Item::new(item_id);
                        player.get_carried_items().get_inventory().add_2(&i, false);
                    }
                    player.get_cache().set(&s("setting_block_global"), 3);
                }
                ActionSender::send_inventory(player);
                player.check_equipment();
                ActionSender::send_stats(player);
                ActionSender::send_equipment_stats(player);
                ActionSender::send_prayers(player, &player.get_prayers().get_active_prayers());
                ActionSender::send_fatigue(player);
                if player.get_cache().has_key(&s("openpk_points")) && player.get_cache().get_long(&s("openpk_points")) > 0 {
                    player.set_open_pk_points(player.get_cache().get_long(&s("openpk_points")));
                }
                player.get_world().get_server().get_game_updater().send_update_packets(player);
                let elixir: i32 = player.get_elixir();
                if elixir > -1 {
                    ActionSender::send_elixir_timer(player, player.get_elixir());
                }
                ActionSender::send_wake_up(player, false, true);
                if !player.is_changing_appearance() && player.get_cache().has_key(&s("tutorial_appearance")) {
                    ActionSender::send_appearance_screen(player);
                }
                if player_in_tutorial_landing {
                    ActionSender::send_box(player, &cat!("@gre@Welcome to the ", player.get_config().f().server_name.get(), " tutorial.% %Most actions are performed with the mouse. To walk around left click on the ground where you want to walk. To interact with something, first move your mouse pointer over it. Then left click or right click to perform different actions% %Try left clicking on one of the guides to talk to her. She will tell you more about how to play"), true);
                }
                ActionSender::send_npc_kills(player);
                ActionSender::send_combat_style(player);
                ActionSender::send_iron_man_mode(player);
                if !player.get_location().in_wilderness() {
                }
                ActionSender::send_friend_list(player);
                ActionSender::send_ignore_list(player);
            } else {
                player.get_channel().close();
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
    pub fn send_released_name_explanation(player: &Player, change_type: UsernameChangeType) {
        if change_type == UsernameChangeType::RELEASED {
            player.player_server_message(MessageType::QUEST, &s("@cya@Your account was deemed inactive and the name claimed by someone else."));
            player.player_server_message(MessageType::QUEST, &cat!("@cya@Your username is now @ora@", player.get_username(), "@cya@ but can be changed with @mag@::rename"));
            player.player_server_message(MessageType::QUEST, &s("@cya@Log in with your new username to stop receiving this message."));
        }
        if change_type == UsernameChangeType::INAPPROPRIATE {
            player.player_server_message(MessageType::QUEST, &s("@cya@Your account name was deemed inappropriate and has been changed."));
            player.player_server_message(MessageType::QUEST, &cat!("@cya@Your username is now @ora@", player.get_username(), "@cya@ but can be changed with @mag@::rename"));
            player.player_server_message(MessageType::QUEST, &s("@cya@Log in with your new username to stop receiving this message."));
        }
    }
    pub fn show_fishing_trawler_interface(player: &Player) {
        let struct_: TrawlerUpdateStruct = TrawlerUpdateStruct::new();
        struct_.f().interface_id.set(6);
        struct_.f().action_id.set(0);
        ActionSender::try_finalize_and_send_packet(OpcodeOut::SEND_FISHING_TRAWLER, &struct_, player);
    }
    pub fn hide_fishing_trawler_interface(player: &Player) {
        let struct_: TrawlerUpdateStruct = TrawlerUpdateStruct::new();
        struct_.f().interface_id.set(6);
        struct_.f().action_id.set(2);
        ActionSender::try_finalize_and_send_packet(OpcodeOut::SEND_FISHING_TRAWLER, &struct_, player);
    }
    pub fn update_fishing_trawler(player: &Player, water_level: i32, minutes_left: i32, fish_caught: i32, net_broken: bool) {
        let struct_: TrawlerUpdateStruct = TrawlerUpdateStruct::new();
        struct_.f().interface_id.set(6);
        struct_.f().action_id.set(1);
        struct_.f().water_level.set(water_level);
        struct_.f().fish_caught.set(fish_caught);
        struct_.f().minutes_left.set(minutes_left);
        struct_.f().is_net_broken.set(if net_broken { 1 } else { 0 });
        ActionSender::try_finalize_and_send_packet(OpcodeOut::SEND_FISHING_TRAWLER, &struct_, player);
    }
    pub fn send_kill_update(player: &Player, killed_hash: i64, killer_hash: i64, type_: i32) {
        return;
    }
    pub fn send_open_auction_house(player: &Player) {
        player.get_world().get_market().add_request_open_auction_house_task(player);
    }
    pub fn send_unlocked_appearances(player: &Player) {
        if !player.supports_player_unlocked_appearances_packet() {
            return;
        }
        let struct_: UnlockedAppearancesStruct = UnlockedAppearancesStruct::new();
        struct_.f().unlocked_hair_styles.set(Array::<bool>::new(0));
        struct_.f().unlocked_body_types.set(Array::<bool>::new(0));
        struct_.f().unlocked_skin_colours.set(player.get_unlocked_skin_colours());
        struct_.f().unlocked_hair_colours.set(Array::<bool>::new(0));
        struct_.f().unlocked_top_colours.set(Array::<bool>::new(0));
        struct_.f().unlocked_bottom_colours.set(Array::<bool>::new(0));
        ActionSender::try_finalize_and_send_packet(OpcodeOut::SEND_UNLOCKED_APPEARANCES, &struct_, player);
    }
    pub fn send_iron_man_mode(player: &Player) {
        let struct_: IronManStruct = IronManStruct::new();
        struct_.f().interface_id.set(2);
        struct_.f().action_id.set(0);
        struct_.f().ironman_type.set(player.get_iron_man());
        struct_.f().ironman_restriction.set(player.get_iron_man_restriction());
        ActionSender::try_finalize_and_send_packet(OpcodeOut::SEND_IRONMAN, &struct_, player);
    }
}
