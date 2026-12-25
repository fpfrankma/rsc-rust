// Translated from com.openrsc.server.model.entity.player.PlayerSettings by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub PlayerSettings(PlayerSettingsFields): Obj, "com.openrsc.server.model.entity.player.PlayerSettings" [] {
        attacked_by: Map<Option<i64>, Option<i64>>,
        privacy_settings: Array<i8>,
        game_settings: Array<bool>,
        appearance: PlayerAppearance,
        player: Player,
    }
    methods {
    }
}

impl PlayerSettings {
    pub const PRIVACY_BLOCK_CHAT_MESSAGES: i32 = 0;
    pub const PRIVACY_BLOCK_PRIVATE_MESSAGES: i32 = 1;
    pub const PRIVACY_BLOCK_TRADE_REQUESTS: i32 = 2;
    pub const PRIVACY_BLOCK_DUEL_REQUESTS: i32 = 3;
    pub const PRIVACY_HIDE_ONLINE_STATUS: i32 = 4;
    pub const GAME_SETTING_AUTO_CAMERA: i32 = 0;
    pub const GAME_SETTING_MOUSE_BUTTONS: i32 = 1;
    pub const GAME_SETTING_SOUND_EFFECTS: i32 = 2;
    #[allow(non_snake_case)]
    pub fn BLOCK_ALL_CACHES() -> &'static Field<Array<Str>> {
        static_field!(Array<Str> = arr!([s("setting_block_all_chat"), s("setting_block_all_private"), s("setting_block_all_trade"), s("setting_block_all_duel"), s("setting_hide_all_status")]))
    }
    pub fn new(player: &Player) -> Self {
        let this = Self::create();
        this.init(player);
        this
    }
    pub fn init(&self, player: &Player) {
        self.f().attacked_by.set(Map::<Option<i64>, Option<i64>>::new());
        self.f().privacy_settings.set(Array::<i8>::new(5));
        self.f().game_settings.set(Array::<bool>::new(3));
        self.f().player.set(player.clone());
    }
    pub fn set_privacy_setting(&self, i: i32, b: i8) {
        if (self.f().privacy_settings.get().at(i) as i32) == (b as i32) {
            return;
        }
        self.f().privacy_settings.get().set(i, b);
        let block_all: bool = (b as i32) == 2;
        if !self.f().player.get().get_cache().has_key(&PlayerSettings::BLOCK_ALL_CACHES().get().at(i)) || self.f().player.get().get_cache().get_boolean(&PlayerSettings::BLOCK_ALL_CACHES().get().at(i)).unwrap() != block_all {
            self.f().player.get().get_cache().store(&PlayerSettings::BLOCK_ALL_CACHES().get().at(i), Some(block_all));
        }
        if i == 1 {
            for pl in self.f().player.get().get_world().get_players().each() {
                if pl.get_social().is_friends_with(self.f().player.get().get_username_hash()) && pl.get_index() != self.f().player.get().get_index() {
                    ActionSender::send_friend_update(&pl, self.f().player.get().get_username_hash(), &self.f().player.get().get_username(), &self.f().player.get().get_former_name());
                }
            }
        } else if i == 4 {
            if !block_all {
                self.f().player.get().set_hide_online(b);
            }
        }
    }
    pub fn get_privacy_setting(&self, i: i32, custom_client: bool) -> i8 {
        if custom_client {
            return self.f().privacy_settings.get().at(i);
        } else {
            if (self.f().privacy_settings.get().at(i) as i32) == 0 {
                return PlayerSettingsBlockingMode::None.id() as i8;
            } else {
                if self.f().player.get().get_cache().has_key(&PlayerSettings::BLOCK_ALL_CACHES().get().at(i)) && self.f().player.get().get_cache().get_boolean(&PlayerSettings::BLOCK_ALL_CACHES().get().at(i)).unwrap() {
                    return PlayerSettingsBlockingMode::All.id() as i8;
                } else {
                    return PlayerSettingsBlockingMode::NonFriends.id() as i8;
                }
            }
        }
        unreachable!()
    }
    pub fn get_game_setting(&self, i: i32) -> bool {
        return self.f().game_settings.get().at(i);
    }
    pub fn set_game_setting(&self, i: i32, b: bool) {
        self.f().game_settings.get().set(i, b);
    }
    pub fn get_appearance(&self) -> PlayerAppearance {
        return self.f().appearance.get();
    }
    pub fn set_appearance(&self, pa: &PlayerAppearance) {
        self.f().appearance.set(pa.clone());
    }
    pub fn add_attacked_by(&self, player: &Player) {
        self.f().attacked_by.get().put(&Some(player.get_username_hash()), &Some(System::current_time_millis()));
    }
    pub fn get_attacked_by(&self) -> Map<Option<i64>, Option<i64>> {
        return self.f().attacked_by.get();
    }
    pub fn last_attacked_by(&self, player: &Player) -> i64 {
        let time: Option<i64> = self.f().attacked_by.get().get(&Some(player.get_username_hash()));
        if !time.is_null() {
            return time.unwrap();
        }
        return 0;
    }
}

java_enum! {
    pub PlayerSettingsBlockingMode(PlayerSettingsBlockingModeFields) "com.openrsc.server.model.entity.player.PlayerSettings$BlockingMode" [] {
        mode: i32,
    }
    constants {
        None = 0 => |it| it.init(0);
        NonFriends = 1 => |it| it.init(1);
        All = 2 => |it| it.init(2);
    }
}

impl PlayerSettingsBlockingMode {
    pub fn init(&self, mode: i32) {
        self.f().mode.set(mode);
    }
    pub fn id(&self) -> i32 {
        return self.f().mode.get();
    }
}
