// Translated from com.openrsc.server.net.rsc.handlers.ItemUnequip by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub ItemUnequip(ItemUnequipFields): Obj, "com.openrsc.server.net.rsc.handlers.ItemUnequip" [PayloadProcessor] {
    }
    methods {
        PAYLOAD_PROCESSOR_PROCESS_ABSTRACTSTRUCT_PLAYER: fn(&Obj, &AbstractStruct, &Player) = |this, payload, player| ItemUnequip::of(this).process_abstractstruct_player(&payload.cast(), player);
    }
}

impl ItemUnequip {
    pub fn process_abstractstruct_player(&self, payload: &EquipStruct, player: &Player) {
        let opcode: OpcodeIn = payload.get_opcode().cast::<OpcodeIn>();
        if opcode.is_null() {
            return;
        }
        if !ItemEquip::pass_check(player, opcode) {
            return;
        }
        let request: UnequipRequest = UnequipRequest::new();
        request.f().player.set(player.clone());
        request.f().sound.set(Some(true));
        if opcode == OpcodeIn::ITEM_UNEQUIP_FROM_INVENTORY {
            player.reset_all_except_dueling();
            let inventory_slot: i32 = payload.f().slot_index.get();
            if inventory_slot < 0 || inventory_slot >= 30 {
                player.set_suspicious_player(true, &s("inventorySlot < 0 or inventorySlot >= 30"));
                return;
            }
            request.f().item.set(player.get_carried_items().get_inventory().get(inventory_slot));
            request.f().inventory_slot.set(inventory_slot);
            request.f().request_type.set(UnequipRequestRequestType::FROM_INVENTORY);
        } else if opcode == OpcodeIn::ITEM_UNEQUIP_FROM_EQUIPMENT {
            return;
        } else if opcode == OpcodeIn::ITEM_REMOVE_TO_BANK {
            return;
        } else {
            return;
        }
        if request.f().item.get().is_null() || !request.f().item.get().get_def(&player.get_world()).is_wieldable() {
            player.set_suspicious_player(true, &s("tried to unequip item null or not wieldable"));
            return;
        }
        player.get_world().get_server().get_plugin_handler().up::<IPluginHandler>().handle_plugin_3(RemoveObjTrigger::CLASS, player, &arr!([player.obj(), request.f().inventory_slot.get().obj(), request.obj()]));
    }
}
