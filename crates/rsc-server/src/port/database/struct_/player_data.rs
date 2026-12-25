// Translated from com.openrsc.server.database.struct.PlayerData by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub PlayerData(PlayerDataFields): Obj, "com.openrsc.server.database.struct.PlayerData" [] {
        player_id: i32,
        group_id: i32,
        combat_style: i32,
        combat_level: i32,
        total_level: i32,
        login_date: i64,
        login_ip: Str,
        x_location: i32,
        y_location: i32,
        fatigue: i32,
        kills: i32,
        deaths: i32,
        npc_kills: i32,
        quest_points: i32,
        block_chat: i8,
        block_private: i8,
        block_trade: i8,
        block_duel: i8,
        camera_auto: bool,
        one_mouse: bool,
        sound_off: bool,
        hair_colour: i32,
        top_colour: i32,
        trouser_colour: i32,
        skin_colour: i32,
        head_sprite: i32,
        body_sprite: i32,
        male: bool,
        username: Str,
        former_name: Str,
        mute_expires: i64,
    }
    methods {
    }
}

impl PlayerData {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
}
