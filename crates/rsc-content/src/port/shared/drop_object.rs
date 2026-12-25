// Translated from com.openrsc.server.plugins.shared.DropObject by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub DropObject(DropObjectFields): Obj, "com.openrsc.server.plugins.shared.DropObject" [] {
    }
    methods {
    }
}

impl DropObject {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn batch_drop<'a>(player: &'a Player, item: &'a Item, from_inventory: Option<bool>, amount_to_drop: i32, total_to_drop: i32, inv_index: i32) -> Later<'a, ()> {
        Box::pin(async move {
            let mut item = item.clone();
            let mut amount_to_drop = amount_to_drop;
            let mut search_item: Item = null();
            let mut found: bool = false;
            if from_inventory.unwrap() {
                if inv_index >= 0 && inv_index < player.get_carried_items().get_inventory().size() {
                    search_item = player.get_carried_items().get_inventory().get(inv_index);
                    if search_item.obj().equals(&item.obj()) {
                        item = search_item.clone();
                        found = true;
                    }
                }
                if !found {
                    item = player.get_carried_items().get_inventory().get(player.get_carried_items().get_inventory().get_last_index_by_id_2(item.get_catalog_id(), &Optional::of(&Some(item.get_noted()))));
                }
            } else {
                item = player.get_carried_items().get_equipment().get(player.get_carried_items().get_equipment().search_equipment_for_item(item.get_catalog_id()));
            }
            if item.is_null() {
                player.message(&s("You don't have the entered amount to drop"));
                return;
            }
            let mut removing_this_iteration: i32 = 1;
            if from_inventory.unwrap() {
                if item.get_amount() > 1 {
                    removing_this_iteration = i32::min(amount_to_drop, item.get_amount());
                }
                if item.get_item_id() != -1 {
                    player.get_carried_items().remove(&Item::new_4(item.get_catalog_id(), removing_this_iteration, item.get_noted(), item.get_item_id()));
                } else {
                    player.get_carried_items().remove(&Item::new_3(item.get_catalog_id(), removing_this_iteration, item.get_noted()));
                }
                amount_to_drop -= removing_this_iteration;
            } else {
                let slot: i32 = player.get_carried_items().get_equipment().search_equipment_for_item(item.get_catalog_id());
                if slot == -1 {
                    return;
                }
                removing_this_iteration = item.get_amount();
                player.get_carried_items().get_equipment().remove(&item, removing_this_iteration);
                ActionSender::send_equipment_stats(player);
                let item_def: ItemDefinition = item.get_def(&player.get_world());
                let appearance: AppearanceId = AppearanceId::get_by_id(Some(item_def.get_appearance_id()));
                if item_def.get_wield_position() < 12 || item_def.get_wield_position() == AppearanceId::SLOT_MORPHING_RING && appearance.id() != AppearanceId::NOTHING.id() {
                    player.update_worn_items(item_def.get_wield_position(), player.get_settings().get_appearance().get_sprite(item_def.get_wield_position()));
                }
                amount_to_drop = 0;
            }
            let ground_item: GroundItem = GroundItem::new_world_int_int_int_int_player_boolean(&player.get_world(), item.get_catalog_id(), player.get_x(), player.get_y(), removing_this_iteration, player, item.get_noted());
            ActionSender::send_sound(player, &s("dropobject"));
            if player.get_world().get_player_long(DataConversions::username_to_hash(&player.get_username())).is_null() {
                return;
            }
            player.get_world().register_item_2(&ground_item, 640 * 300);
            if !Functions::ifinterrupted() && amount_to_drop > 0 {
                Functions::delay().await;
                DropObject::batch_drop(player, &item, from_inventory, amount_to_drop, total_to_drop, -1).await;
            }
        })
    }
}
