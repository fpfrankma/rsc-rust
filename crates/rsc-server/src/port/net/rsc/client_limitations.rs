// Translated from com.openrsc.server.net.rsc.ClientLimitations by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub ClientLimitations(ClientLimitationsFields): Obj, "com.openrsc.server.net.rsc.ClientLimitations" [] {
        no_support: i32,
        mod_jmod_support: i32,
        authentic_sounds_only: i32,
        max_animation_id: i32,
        max_item_id: i32,
        max_npc_id: i32,
        max_scenery_id: i32,
        max_prayer_id: i32,
        max_spell_id: i32,
        max_skill_id: i32,
        max_roof_id: i32,
        max_texture_id: i32,
        max_tile_id: i32,
        max_boundary_id: i32,
        max_tele_bubble_id: i32,
        max_projectile_sprite: i32,
        max_skin_color: i32,
        max_hair_color: i32,
        max_clothing_color: i32,
        max_quest_id: i32,
        max_dialogue_options: i32,
        max_bank_items: i32,
        max_server_id: i32,
        max_friends: i32,
        max_ignore: i32,
        map_hash: Str,
        supports_mod_sprites: i32,
        number_of_sounds: i32,
        supports_item_bank: bool,
        supports_confirm_trade: bool,
        supports_integer_stacks: bool,
        supports_click_mine: bool,
        supports_click_woodcut: bool,
        supports_click_fish: bool,
        supports_typed_pickaxes: bool,
        supports_skill_update: bool,
        supports_system_update_timer: bool,
        supports_message_box: bool,
    }
    methods {
    }
}

impl ClientLimitations {
    pub fn new(client_version: i32) -> Self {
        let this = Self::create();
        this.init(client_version);
        this
    }
    pub fn init(&self, client_version: i32) {
        self.f().no_support.set(0);
        self.f().mod_jmod_support.set(1);
        self.f().authentic_sounds_only.set(37);
        self.f().supports_mod_sprites.set(0);
        self.f().number_of_sounds.set(0);
        self.f().supports_item_bank.set(false);
        self.f().supports_confirm_trade.set(false);
        self.f().supports_integer_stacks.set(false);
        self.f().supports_click_mine.set(false);
        self.f().supports_click_woodcut.set(false);
        self.f().supports_click_fish.set(false);
        self.f().supports_typed_pickaxes.set(false);
        self.f().supports_skill_update.set(false);
        self.f().supports_system_update_timer.set(false);
        self.f().supports_message_box.set(false);
        self.set_known_limitations(client_version);
    }
    pub fn set_known_limitations(&self, client_version: i32) {
        self.f().max_friends.set(50);
        self.f().max_ignore.set(50);
        if client_version >= 38 && client_version <= 40 {
            self.f().max_animation_id.set(115);
            self.f().max_item_id.set(306);
            self.f().max_npc_id.set(157);
            self.f().max_scenery_id.set(179);
            self.f().max_prayer_id.set(-1);
            if client_version == 38 {
                self.f().max_skill_id.set(18);
                self.f().max_spell_id.set(10);
            } else {
                self.f().max_skill_id.set(15);
                self.f().max_spell_id.set(8);
            }
            self.f().max_roof_id.set(-1);
            self.f().max_texture_id.set(-1);
            self.f().max_tile_id.set(2);
            self.f().max_boundary_id.set(46);
            self.f().max_tele_bubble_id.set(-1);
            self.f().max_projectile_sprite.set(2);
            self.f().max_skin_color.set(4);
            self.f().max_hair_color.set(9);
            self.f().max_clothing_color.set(14);
            self.f().max_quest_id.set(-1);
            self.f().max_dialogue_options.set(5);
            self.f().max_bank_items.set(0);
            self.f().map_hash.set(s("14"));
            self.f().max_server_id.set(1000);
        } else if client_version == 69 {
            self.f().max_animation_id.set(122);
            self.f().max_item_id.set(382);
            self.f().max_npc_id.set(173);
            self.f().max_scenery_id.set(194);
            self.f().max_prayer_id.set(13);
            self.f().max_skill_id.set(15);
            self.f().max_spell_id.set(8);
            self.f().max_roof_id.set(-1);
            self.f().max_texture_id.set(-1);
            self.f().max_tile_id.set(2);
            self.f().max_boundary_id.set(47);
            self.f().max_tele_bubble_id.set(-1);
            self.f().max_projectile_sprite.set(2);
            self.f().max_skin_color.set(4);
            self.f().max_hair_color.set(9);
            self.f().max_clothing_color.set(14);
            self.f().max_quest_id.set(15);
            self.f().max_dialogue_options.set(5);
            self.f().max_bank_items.set(0);
            self.f().map_hash.set(s("20"));
            self.f().max_server_id.set(1000);
        } else if client_version == 115 {
            self.f().max_animation_id.set(122);
            self.f().max_item_id.set(581);
            self.f().max_npc_id.set(249);
            self.f().max_scenery_id.set(260);
            self.f().max_prayer_id.set(13);
            self.f().max_skill_id.set(15);
            self.f().max_spell_id.set(8);
            self.f().max_roof_id.set(2);
            self.f().max_texture_id.set(31);
            self.f().max_tile_id.set(10);
            self.f().max_boundary_id.set(73);
            self.f().max_tele_bubble_id.set(-1);
            self.f().max_projectile_sprite.set(2);
            self.f().max_skin_color.set(4);
            self.f().max_hair_color.set(9);
            self.f().max_clothing_color.set(14);
            self.f().max_quest_id.set(16);
            self.f().max_dialogue_options.set(5);
            self.f().max_bank_items.set(48);
            self.f().map_hash.set(s("27"));
            self.f().max_server_id.set(1500);
        } else if client_version >= 177 && client_version <= 235 {
            if client_version >= 224 {
                self.f().supports_mod_sprites.set(1);
            }
            self.f().max_animation_id.set(228);
            self.f().max_item_id.set(1289);
            self.f().max_npc_id.set(793);
            self.f().max_scenery_id.set(1188);
            self.f().max_prayer_id.set(13);
            self.f().max_spell_id.set(47);
            self.f().max_skill_id.set(17);
            self.f().max_roof_id.set(5);
            self.f().max_texture_id.set(54);
            self.f().max_tile_id.set(24);
            self.f().max_boundary_id.set(213);
            self.f().max_tele_bubble_id.set(1);
            self.f().max_projectile_sprite.set(6);
            self.f().max_skin_color.set(4);
            self.f().max_hair_color.set(9);
            self.f().max_clothing_color.set(14);
            self.f().max_quest_id.set(49);
            self.f().map_hash.set(s("63"));
            self.f().max_dialogue_options.set(5);
            self.f().max_bank_items.set(48 * 4);
            self.f().number_of_sounds.set(37);
            self.f().max_server_id.set(5000);
        }
        if client_version == 140 {
            self.f().max_animation_id.set(174);
            self.f().max_item_id.set(736);
            self.f().max_npc_id.set(371);
            self.f().max_scenery_id.set(381);
            self.f().max_prayer_id.set(13);
            self.f().max_spell_id.set(37);
            self.f().max_skill_id.set(16);
            self.f().max_roof_id.set(4);
            self.f().max_texture_id.set(34);
            self.f().max_tile_id.set(16);
            self.f().max_boundary_id.set(112);
            self.f().max_tele_bubble_id.set(1);
            self.f().max_projectile_sprite.set(6);
            self.f().max_skin_color.set(4);
            self.f().max_hair_color.set(9);
            self.f().max_clothing_color.set(14);
            self.f().max_quest_id.set(26);
            self.f().map_hash.set(s("39"));
            self.f().max_dialogue_options.set(5);
            self.f().max_bank_items.set(48 * 2);
            self.f().number_of_sounds.set(37);
            self.f().max_server_id.set(2500);
        }
        if client_version >= 72 {
            self.f().supports_item_bank.set(true);
        }
        if client_version >= 97 {
            self.f().max_friends.set(100);
        }
        if client_version >= 105 {
            self.f().supports_integer_stacks.set(true);
        }
        if client_version >= 106 {
            self.f().supports_confirm_trade.set(true);
        }
        if client_version >= 110 {
            self.f().supports_skill_update.set(true);
        }
        if client_version >= 120 {
            self.f().supports_message_box.set(true);
        }
        if client_version >= 124 {
            self.f().supports_click_mine.set(true);
            self.f().supports_click_fish.set(true);
        }
        if client_version >= 128 {
            self.f().supports_click_woodcut.set(true);
        }
        if client_version >= 170 {
            self.f().supports_typed_pickaxes.set(true);
        }
        if client_version >= 185 {
            self.f().supports_system_update_timer.set(true);
        }
        if client_version >= 196 {
            self.f().max_friends.set(200);
        }
        if client_version >= 200 {
            self.f().max_ignore.set(100);
        }
    }
}
