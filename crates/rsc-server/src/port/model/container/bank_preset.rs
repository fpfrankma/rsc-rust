// Translated from com.openrsc.server.model.container.BankPreset by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub BankPreset(BankPresetFields): Obj, "com.openrsc.server.model.container.BankPreset" [] {
        inventory: Array<Item>,
        equipment: Array<Item>,
        player: Player,
    }
    methods {
    }
}

impl BankPreset {
    pub const PRESET_COUNT: i32 = 2;
    pub fn new(player: &Player) -> Self {
        let this = Self::create();
        this.init(player);
        this
    }
    pub fn init(&self, player: &Player) {
        self.f().player.set(player.clone());
        self.f().inventory.set(Array::<Item>::new(Inventory::MAX_SIZE));
        self.f().equipment.set(Array::<Item>::new(Equipment::SLOT_COUNT));
        {
            let mut i: i32 = 0;
            while i < self.f().inventory.get().len() {
                self.f().inventory.get().set(i, Item::new(ItemId::NOTHING.id()));
                i += 1;
            }
        }
        {
            let mut i: i32 = 0;
            while i < self.f().equipment.get().len() {
                self.f().equipment.get().set(i, Item::new(ItemId::NOTHING.id()));
                i += 1;
            }
        }
    }
    pub fn get_inventory(&self) -> Array<Item> {
        return self.f().inventory.get();
    }
    pub fn get_equipment(&self) -> Array<Item> {
        return self.f().equipment.get();
    }
    pub fn attempt_preset_loadout(&self) {
        let mut slots_needed: i32 = 0;
        {
            let mut slot_id: i32 = 0;
            while slot_id < self.f().equipment.get().len() {
                'step1: {
                    let item_needed: Item = self.f().equipment.get().at(slot_id);
                    let item_held: Item = self.f().player.get().get_carried_items().get_equipment().get(slot_id);
                    if item_held.is_null() || item_held.get_catalog_id() == ItemId::NOTHING.id() {
                        break 'step1;
                    }
                    if !self.f().player.get().get_carried_items().get_equipment().has_equipped(item_needed.get_catalog_id()) {
                        if !item_held.is_null() {
                            if self.f().player.get().get_bank().count_id(item_held.get_catalog_id()) == 0 {
                                slots_needed += 1;
                            }
                        }
                    }
                }
                slot_id += 1;
            }
        }
        let items: List<Option<i32>> = List::<Option<i32>>::new();
        {
            let mut slot_id: i32 = 0;
            while slot_id < self.f().inventory.get().len() {
                'step2: {
                    let item_held: Item = self.f().player.get().get_carried_items().get_inventory().get(slot_id);
                    if item_held.is_null() || item_held.get_catalog_id() == ItemId::NOTHING.id() {
                        break 'step2;
                    }
                    if self.f().player.get().get_bank().count_id(item_held.get_catalog_id()) == 0 && !items.contains(&Some(item_held.get_catalog_id())) {
                        slots_needed += 1;
                    }
                    items.add(&Some(item_held.get_catalog_id()));
                }
                slot_id += 1;
            }
        }
        if slots_needed + self.f().player.get().get_bank().size() > self.f().player.get().get_world().get_max_bank_size() {
            self.f().player.get().message(&s("Not enough room in your bank to deposit your inventory."));
            return;
        }
        for catalog_id in items.each() {
            let item: Item = self.f().player.get().get_carried_items().get_inventory().get(self.f().player.get().get_carried_items().get_inventory().get_last_index_by_id(catalog_id.unwrap()));
            if item.is_null() {
                continue;
            }
            self.f().player.get().get_bank().deposit_item_from_inventory(item.get_catalog_id(), item.get_amount(), Some(false));
        }
        {
            let mut slot_id: i32 = 0;
            while slot_id < self.f().equipment.get().len() {
                'step3: {
                    let item_needed: Item = self.f().equipment.get().at(slot_id);
                    let item_held: Item = self.f().player.get().get_carried_items().get_equipment().get(slot_id);
                    let mut needed_catalog_id: i32 = -1;
                    let mut held_catalog_id: i32 = -1;
                    if !item_needed.is_null() {
                        needed_catalog_id = item_needed.get_catalog_id();
                    }
                    if !item_held.is_null() {
                        held_catalog_id = item_held.get_catalog_id();
                    }
                    if held_catalog_id == needed_catalog_id {
                        break 'step3;
                    }
                    if held_catalog_id != ItemId::NOTHING.id() {
                        let uer: UnequipRequest = UnequipRequest::new_4(&self.f().player.get(), &item_held, UnequipRequestRequestType::FROM_BANK, Some(false));
                        uer.f().equipment_slot.set(EquipmentEquipmentSlot::get(slot_id));
                        if !self.f().player.get().get_carried_items().get_equipment().unequip_item_2(&uer, false) {
                            self.f().player.get().message(&cat!("Could not deposit item: ", item_held.get_def(&self.f().player.get().get_world()).get_name()));
                            return;
                        }
                    }
                    if needed_catalog_id == ItemId::NOTHING.id() {
                        break 'step3;
                    }
                    if self.f().player.get().get_bank().count_id(needed_catalog_id) == 0 {
                        self.f().player.get().message(&cat!("Could not withdraw item: ", item_needed.get_def(&self.f().player.get().get_world()).get_name()));
                        break 'step3;
                    }
                    if item_needed.get_catalog_id() != ItemId::NOTHING.id() {
                        let er: EquipRequest = EquipRequest::new_4(&self.f().player.get(), &item_needed, EquipRequestRequestType::FROM_BANK, Some(false));
                        self.f().player.get().get_carried_items().get_equipment().equip_item_2(&er, false);
                    }
                }
                slot_id += 1;
            }
        }
        {
            let mut slot_id: i32 = 0;
            while slot_id < self.f().inventory.get().len() {
                'step4: {
                    let item_needed: Item = self.f().inventory.get().at(slot_id);
                    let mut needed_catalog_id: i32 = -1;
                    if !item_needed.is_null() {
                        needed_catalog_id = item_needed.get_catalog_id();
                    }
                    if needed_catalog_id == ItemId::NOTHING.id() {
                        break 'step4;
                    }
                    if self.f().player.get().get_bank().count_id(needed_catalog_id) == 0 {
                        self.f().player.get().message(&cat!("Could not withdraw item: ", item_needed.get_def(&self.f().player.get().get_world()).get_name()));
                        break 'step4;
                    }
                    self.f().player.get().get_bank().withdraw_item_to_inventory_4(Some(item_needed.get_catalog_id()), Some(item_needed.get_amount()), Some(item_needed.get_noted()), false);
                }
                slot_id += 1;
            }
        }
        ActionSender::send_inventory(&self.f().player.get());
        ActionSender::send_equipment(&self.f().player.get());
        ActionSender::send_equipment_stats(&self.f().player.get());
        self.f().player.get().reset_bank();
        self.f().player.get().save();
    }
}
