// Translated from com.openrsc.server.net.rsc.handlers.ItemDropHandler by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub ItemDropHandler(ItemDropHandlerFields): Obj, "com.openrsc.server.net.rsc.handlers.ItemDropHandler" [PayloadProcessor] {
    }
    methods {
        PAYLOAD_PROCESSOR_PROCESS_ABSTRACTSTRUCT_PLAYER: fn(&Obj, &AbstractStruct, &Player) = |this, payload, player| ItemDropHandler::of(this).process_abstractstruct_player(&payload.cast(), player);
    }
}

impl ItemDropHandler {
    pub fn process_abstractstruct_player(&self, payload: &ItemCommandStruct, player: &Player) {
        if player.in_combat() {
            player.message(&s("You can't do that whilst you are fighting"));
            player.reset_path();
            return;
        }
        if player.get_duel().is_dueling() {
            return;
        }
        if player.is_busy() {
            player.reset_path();
            return;
        }
        if player.get_trade().is_trade_active() || player.get_duel().is_duel_active() && !player.in_combat() {
            return;
        }
        player.reset_all();
        let inventory_slot: i32 = payload.f().index.get();
        let mut amount: i32 = 0;
        let respect_drop_x: bool = false;
        if respect_drop_x {
            amount = payload.f().amount.get();
        } else {
            amount = 0;
        }
        if inventory_slot < -1 || inventory_slot >= player.get_carried_items().get_inventory().size() {
            player.set_suspicious_player(true, &s("item drop item inventorySlot < -1 or inventorySlot >= inv size"));
            return;
        }
        let mut tempitem: Item = null();
        if inventory_slot != -1 {
            tempitem = player.get_carried_items().get_inventory().get(inventory_slot);
            if !respect_drop_x {
                amount = tempitem.get_amount();
            }
        }
        if tempitem.is_null() || tempitem.get_catalog_id() == ItemId::NOTHING.id() {
            return;
        }
        let item: Item = Item::new_4(tempitem.get_catalog_id(), amount, tempitem.get_noted(), tempitem.get_item_id());
        if amount <= 0 {
            return;
        }
        if item.get_noted() {
            player.message(&s("Notes have been disabled; you cannot drop them anymore."));
            player.message(&s("You may either deposit it in the bank or sell to a shop instead."));
            return;
        }
        if item.get_catalog_id() > player.get_client_limitations().f().max_item_id.get() {
            player.message(&s("You don't even know what that is...!"));
            player.message(&s("Definitely update your client before trying to drop that item."));
            return;
        }
        if inventory_slot != -1 {
            let id_count: i32 = player.get_carried_items().get_inventory().count_id_2(item.get_catalog_id(), &Optional::of(&Some(item.get_noted())));
            if amount > id_count {
                amount = id_count;
            }
        }
        let from_inventory: bool = inventory_slot != -1;
        item.get_item_status().set_amount(amount);
        if !player.get_walking_queue().finished() {
            player.set_drop_item_event(inventory_slot, &item);
        } else {
            player.set_drop_item_event(inventory_slot, &item);
            player.run_drop_event(from_inventory);
        }
    }
}
