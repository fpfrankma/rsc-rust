// Translated from com.openrsc.server.net.rsc.handlers.BankHandler by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub BankHandler(BankHandlerFields): Obj, "com.openrsc.server.net.rsc.handlers.BankHandler" [PayloadProcessor] {
    }
    methods {
        PAYLOAD_PROCESSOR_PROCESS_ABSTRACTSTRUCT_PLAYER: fn(&Obj, &AbstractStruct, &Player) = |this, payload, player| BankHandler::of(this).process_abstractstruct_player(&payload.cast(), player);
    }
}

impl BankHandler {
    pub fn process_abstractstruct_player(&self, payload: &IncomingBankStruct, player: &Player) {
        if player.is_busy() || player.is_ranging() || player.get_trade().is_trade_active() || player.get_duel().is_duel_active() || player.in_combat() {
            player.reset_bank();
            return;
        }
        if !player.accessing_bank() {
            player.set_suspicious_player(true, &s("bank handler packet player not accessing bank"));
            player.reset_bank();
            return;
        }
        let opcode: OpcodeIn = payload.get_opcode().cast::<OpcodeIn>();
        if opcode.is_null() {
            return;
        }
        let mut catalog_id: i32 = 0;
        let mut amount: i32 = 0;
        let mut preset_slot: i32 = 0;
        let mut wants_notes: bool = false;
        match opcode.checked() {
            OpcodeIn::BANK_CLOSE => {
                player.reset_bank();
            }
            OpcodeIn::BANK_WITHDRAW => {
                catalog_id = payload.f().catalog_id.get();
                amount = payload.f().amount.get();
                if catalog_id < 0 || catalog_id >= player.get_world().get_server().get_entity_handler().get_item_count() || amount <= 0 {
                    return;
                }
                player.get_bank().withdraw_item_to_inventory(Some(catalog_id), Some(amount), Some(wants_notes));
            }
            OpcodeIn::BANK_DEPOSIT => {
                catalog_id = payload.f().catalog_id.get();
                amount = payload.f().amount.get();
                if catalog_id < 0 || catalog_id >= player.get_world().get_server().get_entity_handler().get_item_count() {
                    return;
                }
                player.get_bank().deposit_item_from_inventory(catalog_id, amount, Some(true));
            }
            OpcodeIn::BANK_DEPOSIT_ALL_FROM_INVENTORY => {
                player.set_suspicious_player(true, &s("Trying to deposit all from inventory without custom bank enabled"));
                return;
            }
            OpcodeIn::BANK_DEPOSIT_ALL_FROM_EQUIPMENT => {
                player.set_suspicious_player(true, &s("bank deposit from equipment on authentic world"));
                return;
            }
            OpcodeIn::BANK_LOAD_PRESET => {
                player.set_suspicious_player(true, &s("bank load preset on authentic world"));
                return;
            }
            OpcodeIn::BANK_SAVE_PRESET => {
                player.set_suspicious_player(true, &s("bank save preset on authentic world"));
                return;
            }
            _ => {
                return;
            }
        }
    }
}
