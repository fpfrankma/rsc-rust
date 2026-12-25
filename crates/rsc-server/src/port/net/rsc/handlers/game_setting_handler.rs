// Translated from com.openrsc.server.net.rsc.handlers.GameSettingHandler by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub GameSettingHandler(GameSettingHandlerFields): Obj, "com.openrsc.server.net.rsc.handlers.GameSettingHandler" [PayloadProcessor] {
    }
    methods {
        PAYLOAD_PROCESSOR_PROCESS_ABSTRACTSTRUCT_PLAYER: fn(&Obj, &AbstractStruct, &Player) = |this, payload, player| GameSettingHandler::of(this).process_abstractstruct_player(&payload.cast(), player);
    }
}

impl GameSettingHandler {
    pub fn process_abstractstruct_player(&self, payload: &GameSettingStruct, player: &Player) {
        let idx: i32 = payload.f().index.get();
        if idx < 0 || idx > 99 {
            player.set_suspicious_player(true, &s("game setting idx < 0 or idx > 99"));
            return;
        }
        let value: i8 = payload.f().value.get() as i8;
        if idx >= 4 {
            if idx == 4 {
                player.get_cache().set(&s("setting_android_longpress"), value as i32);
            } else if idx == 7 {
                player.get_cache().store(&s("setting_android_holdnchoose"), Some((value as i32) == 1));
            } else if idx == 8 {
                player.get_cache().store(&s("block_tab_messages"), Some((value as i32) == 1));
            } else if idx == 9 {
                player.get_cache().set(&s("setting_block_global"), value as i32);
            } else if idx == 10 {
                player.get_cache().store(&s("p_xp_notifications_enabled"), Some((value as i32) == 1));
            } else if idx == 11 {
                player.get_cache().store(&s("p_block_invites"), Some((value as i32) == 1));
            } else if idx == 16 {
                player.get_cache().set(&s("setting_volume_function"), value as i32);
            } else if idx == 17 {
                player.get_cache().set(&s("setting_swipe_rotate_mode"), value as i32);
            } else if idx == 18 {
                player.get_cache().set(&s("setting_swipe_scroll_mode"), value as i32);
            } else if idx == 19 {
                player.get_cache().set(&s("setting_press_delay"), value as i32);
            } else if idx == 20 {
                player.get_cache().set(&s("setting_font_size"), value as i32);
            } else if idx == 21 {
                player.get_cache().store(&s("setting_hold_choose"), Some((value as i32) == 1));
            } else if idx == 22 {
                player.get_cache().set(&s("setting_swipe_zoom_mode"), value as i32);
            } else if idx == 23 {
                player.get_cache().set(&s("setting_last_zoom"), value as i32);
            } else if idx == 24 {
                player.get_cache().store(&s("setting_batch_progressbar"), Some((value as i32) == 1));
            } else if idx == 25 {
                player.get_cache().store(&s("setting_experience_drops"), Some((value as i32) == 1));
            } else if idx == 26 {
                player.get_cache().store(&s("setting_showroof"), Some((value as i32) == 1));
            } else if idx == 27 {
                player.get_cache().store(&s("setting_showfog"), Some((value as i32) == 1));
            } else if idx == 28 {
                player.get_cache().set(&s("setting_ground_items"), value as i32);
            } else if idx == 29 {
                player.get_cache().store(&s("setting_auto_messageswitch"), Some((value as i32) == 1));
            } else if idx == 30 {
                player.get_cache().store(&s("setting_side_menu"), Some((value as i32) == 1));
            } else if idx == 31 {
                player.get_cache().store(&s("setting_kill_feed"), Some((value as i32) == 1));
            } else if idx == 32 {
                player.get_cache().set(&s("setting_fightmode_selector"), value as i32);
            } else if idx == 33 {
                player.get_cache().set(&s("setting_experience_counter"), value as i32);
            } else if idx == 34 {
                player.get_cache().store(&s("setting_inventory_count"), Some((value as i32) == 1));
            } else if idx == 35 {
                player.get_cache().store(&s("setting_floating_nametags"), Some((value as i32) == 1));
            } else if idx == 36 {
                player.get_cache().store(&s("party_block_invites"), Some((value as i32) == 1));
            } else if idx == 37 {
                player.get_cache().store(&s("android_inv_toggle"), Some((value as i32) == 1));
            } else if idx == 38 {
                player.get_cache().store(&s("show_npc_kc"), Some((value as i32) == 1));
            } else if idx == 39 {
                player.get_cache().store(&s("custom_ui"), Some((value as i32) == 1));
            } else if idx == 40 {
                player.get_cache().store(&s("setting_hide_login_box"), Some((value as i32) == 1));
            } else if idx == 41 {
                player.get_cache().store(&s("setting_block_global_friend"), Some((value as i32) == 1));
            } else if idx == 42 {
                player.get_cache().store(&s("setting_showunderground_flicker"), Some((value as i32) == 1));
            } else if idx == 43 {
                player.get_cache().set(&s("setting_status_bar"), value as i32);
            } else if idx == 44 {
                player.get_cache().store(&s("show_recent_npc_kc"), Some((value as i32) == 1));
            } else if idx == 45 {
                player.get_cache().store(&s("setting_ground_item_names"), Some((value as i32) == 1));
            } else if idx == 46 {
                player.get_cache().store(&s("want_nature_rune_protection"), Some((value as i32) == 1));
            }
            return;
        }
        if idx == 0 {
            player.get_settings().set_game_setting(PlayerSettings::GAME_SETTING_AUTO_CAMERA, payload.f().camera_mode_auto.get() == 1);
        } else if idx == 1 {
            let changes_left: i32 = player.get_pk_changes();
            if changes_left > 0 {
                player.set_pk_mode(payload.f().player_killer.get());
                player.set_pk_changes(changes_left - 1);
                player.get_update_flags().set_appearance_changed(true);
            }
        } else if idx == 2 {
            player.get_settings().set_game_setting(PlayerSettings::GAME_SETTING_MOUSE_BUTTONS, payload.f().mouse_button_one.get() == 1);
        } else if idx == 3 {
            player.get_settings().set_game_setting(PlayerSettings::GAME_SETTING_SOUND_EFFECTS, payload.f().sound_disabled.get() == 1);
        }
        ActionSender::send_game_settings(player);
    }
}
