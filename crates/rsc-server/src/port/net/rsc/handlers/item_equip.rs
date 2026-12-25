// Translated from com.openrsc.server.net.rsc.handlers.ItemEquip by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub ItemEquip(ItemEquipFields): Obj, "com.openrsc.server.net.rsc.handlers.ItemEquip" [PayloadProcessor] {
    }
    methods {
        PAYLOAD_PROCESSOR_PROCESS_ABSTRACTSTRUCT_PLAYER: fn(&Obj, &AbstractStruct, &Player) = |this, payload, player| ItemEquip::of(this).process_abstractstruct_player(&payload.cast(), player);
    }
}

impl ItemEquip {
    pub fn process_abstractstruct_player(&self, payload: &EquipStruct, player: &Player) {
        let opcode: OpcodeIn = payload.get_opcode().cast::<OpcodeIn>();
        if opcode.is_null() {
            return;
        }
        if !ItemEquip::pass_check(player, opcode) {
            return;
        }
        let request: EquipRequest = EquipRequest::new();
        request.f().player.set(player.clone());
        request.f().sound.set(true);
        if opcode == OpcodeIn::ITEM_EQUIP_FROM_INVENTORY {
            player.reset_all_except_dueling();
            let inventory_slot: i32 = payload.f().slot_index.get();
            if inventory_slot < 0 || inventory_slot >= 30 {
                player.set_suspicious_player(true, &s("inventorySlot < 0 or inventorySlot >= 30"));
                return;
            }
            request.f().item.set(player.get_carried_items().get_inventory().get(inventory_slot));
            request.f().request_type.set(EquipRequestRequestType::FROM_INVENTORY);
            request.f().inventory_slot.set(inventory_slot);
        } else if opcode == OpcodeIn::ITEM_EQUIP_FROM_BANK {
            player.set_suspicious_player(true, &s("tried to equip from bank on a classic world"));
            return;
        } else {
            return;
        }
        if request.f().item.get().is_null() || !request.f().item.get().get_def(&player.get_world()).is_wieldable() {
            player.set_suspicious_player(true, &s("tried to equip item null or not wieldable"));
            return;
        }
        if !player.get_config().f().member_world.get() && request.f().item.get().get_def(&player.get_world()).is_members_only() {
            player.message(&s("You need to be a member to use this object"));
            return;
        }
        if opcode == OpcodeIn::ITEM_EQUIP_FROM_INVENTORY {
            if request.f().item.get().is_wielded() {
                player.set_suspicious_player(true, &s("tried to equip an item that was already wielded"));
                return;
            }
        }
        player.get_world().get_server().get_plugin_handler().up::<IPluginHandler>().handle_plugin_3(WearObjTrigger::CLASS, player, &arr!([player.obj(), request.f().inventory_slot.get().obj(), request.obj()]));
    }
    pub fn pass_check(player: &Player, opcode: OpcodeIn) -> bool {
        if opcode.is_null() || player.is_busy() && !player.in_combat() {
            return false;
        } else if player.get_duel().is_duel_active() && player.get_duel().get_duel_setting(3) {
            player.message(&s("No extra items may be worn during this duel!"));
            return false;
        }
        return true;
    }
}
