// Translated from com.openrsc.server.net.rsc.handlers.PlayerAppearanceUpdater by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub PlayerAppearanceUpdater(PlayerAppearanceUpdaterFields): Obj, "com.openrsc.server.net.rsc.handlers.PlayerAppearanceUpdater" [PayloadProcessor] {
    }
    methods {
        PAYLOAD_PROCESSOR_PROCESS_ABSTRACTSTRUCT_PLAYER: fn(&Obj, &AbstractStruct, &Player) = |this, payload, player| PlayerAppearanceUpdater::of(this).process_abstractstruct_player(&payload.cast(), player);
    }
}

impl PlayerAppearanceUpdater {
    pub fn process_abstractstruct_player(&self, payload: &PlayerAppearanceStruct, player: &Player) {
        if !player.is_changing_appearance() {
            player.set_suspicious_player(true, &s("player appearance packet without changing appearance"));
            return;
        }
        let head_restrictions: i8 = payload.f().head_restrictions.get();
        let head_type: i8 = payload.f().head_type.get();
        let body_type: i8 = payload.f().body_type.get();
        if (head_type as i32) == 6 && (body_type as i32) == 4 {
            player.set_suspicious_player(true, &s("player attempted to create a bearded lady"));
            ActionSender::send_appearance_screen(player);
            return;
        }
        let tutorial_appearance: bool = player.get_cache().has_key(&s("tutorial_appearance"));
        if tutorial_appearance {
            player.get_cache().remove(&s("tutorial_appearance"));
        }
        player.set_changing_appearance(false);
        let must_equal2: i8 = payload.f().must_equal2.get();
        if (must_equal2 as i32) != 2 {
            player.set_suspicious_player(true, &s("4th byte of player appearance packet wasn't equal to 2"));
            return;
        }
        let hair_colour: i32 = payload.f().hair_colour.get();
        let top_colour: i32 = payload.f().top_colour.get();
        let trouser_colour: i32 = payload.f().trouser_colour.get();
        let skin_colour: i32 = payload.f().skin_colour.get();
        let ironman_mode: i32 = payload.f().ironman_mode.get();
        let is_one_xp: i32 = payload.f().is_one_xp.get();
        let head_sprite: i32 = (head_type as i32) + 1;
        let body_sprite: i32 = (body_type as i32) + 1;
        let appearance: PlayerAppearance = PlayerAppearance::new(hair_colour, top_colour, trouser_colour, skin_colour, head_sprite, body_sprite);
        if !appearance.is_valid(player) {
            player.set_suspicious_player(true, &s("player invalid appearance"));
            return;
        }
        player.set_male((head_restrictions as i32) == 1);
        if player.is_male() {
            {
                let inv: Inventory = player.get_carried_items().get_inventory();
                {
                    let mut slot: i32 = 0;
                    while slot < inv.size() {
                        let i: Item = inv.get(slot);
                        if i.is_wieldable(&player.get_world()) && i.get_def(&player.get_world()).get_wield_position() == 1 && i.is_wielded() && i.get_def(&player.get_world()).is_female_only() {
                            player.get_carried_items().get_equipment().unequip_item(&UnequipRequest::new_4(player, &i, UnequipRequestRequestType::FROM_INVENTORY, Some(false)));
                            ActionSender::send_inventory_update_item(player, slot);
                            break;
                        }
                        slot += 1;
                    }
                }
            }
        }
        let old_worn: Array<i32> = player.get_worn_items();
        let old_appearance: Array<i32> = player.get_settings().get_appearance().get_sprites();
        player.get_settings().set_appearance(&appearance);
        let new_appearance: Array<i32> = player.get_settings().get_appearance().get_sprites();
        for i in 0..12 {
            if old_worn.at(i) == old_appearance.at(i) {
                player.update_worn_items(i, new_appearance.at(i));
            }
        }
        if player.get_last_login() == 0_i64 || tutorial_appearance {
        }
    }
}
