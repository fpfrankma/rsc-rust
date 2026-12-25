// Translated from com.openrsc.server.model.container.CarriedItems by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub CarriedItems(CarriedItemsFields): Obj, "com.openrsc.server.model.container.CarriedItems" [] {
        inventory: Inventory,
        equipment: Equipment,
        player: Player,
    }
    methods {
    }
}

impl CarriedItems {
    pub fn new(player: &Player) -> Self {
        let this = Self::create();
        this.init(player);
        this
    }
    pub fn init(&self, player: &Player) {
        self.f().player.set(player.clone());
    }
    pub fn set_inventory(&self, inventory: &Inventory) {
        self.f().inventory.set(inventory.clone());
    }
    pub fn get_inventory(&self) -> Inventory {
        return self.f().inventory.get();
    }
    pub fn set_equipment(&self, equipment: &Equipment) {
        self.f().equipment.set(equipment.clone());
    }
    pub fn get_equipment(&self) -> Equipment {
        return self.f().equipment.get();
    }
    pub fn has_catalog_id(&self, catalog_id: i32) -> bool {
        return self.has_catalog_id_2(catalog_id, &Optional::of(&Some(false)));
    }
    pub fn has_catalog_id_2(&self, catalog_id: i32, noted: &Optional<Option<bool>>) -> bool {
        if !noted.is_present() {
            if self.get_inventory().has_catalog_id(catalog_id) {
                return true;
            } else {
                return self.get_equipment().has_catalog_id(catalog_id);
            }
        } else {
            let is_noted: bool = noted.get().unwrap();
            if self.get_inventory().has_catalog_id_2(catalog_id, is_noted) {
                return true;
            } else {
                return self.get_equipment().has_catalog_id(catalog_id);
            }
        }
        unreachable!()
    }
    pub fn shatter(&self, item: &Item) {
        let mut item_to_shatter: Item = self.get_equipment().get(self.get_equipment().search_equipment_for_item(item.get_catalog_id()));
        item_to_shatter = self.get_inventory().get(self.get_inventory().get_last_index_by_id(item.get_catalog_id()));
        if item_to_shatter.is_null() {
            return;
        }
        self.remove(&item_to_shatter);
        self.f().player.get().message(&cat!("Your ", self.f().player.get().get_world().get_server().get_entity_handler().get_item_def(item_to_shatter.get_catalog_id()).get_name(), " shatters"));
    }
    pub fn remove(&self, item: &Item) -> i64 {
        return self.remove_item_boolean(item, true);
    }
    pub fn remove_item_boolean(&self, item: &Item, update_client: bool) -> i64 {
        let mut item = item.clone();
        let mut to_remove: Item = item.clone();
        if item.get_item_id() == -1 {
            to_remove = self.get_inventory().get(self.get_inventory().get_last_index_by_id_2(item.get_catalog_id(), &Optional::of(&Some(item.get_noted()))));
            if !to_remove.is_null() {
                item = Item::new_4(to_remove.get_catalog_id(), item.get_amount(), to_remove.get_noted(), to_remove.get_item_id());
            }
        }
        if !to_remove.is_null() && self.get_inventory().count_id_2(to_remove.get_catalog_id(), &Optional::of(&Some(to_remove.get_noted()))) >= item.get_amount() {
            return self.get_inventory().remove(&item, update_client);
        } else {
            to_remove = self.get_equipment().get(self.get_equipment().search_equipment_for_item(item.get_catalog_id()));
            if !to_remove.is_null() && to_remove.get_amount() >= item.get_amount() {
                item = Item::new_4(to_remove.get_catalog_id(), item.get_amount(), to_remove.get_noted(), to_remove.get_item_id());
                return self.get_equipment().remove(&item, item.get_amount()) as i64;
            }
        }
        return -1;
    }
    pub fn remove_items(&self, items: &Array<Item>) -> bool {
        return self.remove_items_boolean(items, true);
    }
    pub fn remove_items_boolean(&self, items: &Array<Item>, update_client: bool) -> bool {
        if items.len() == 0 {
            return false;
        }
        let inventory_items: List<Item> = List::<Item>::new();
        let mut equipment_items: List<Item> = null();
        {
            {
                for item in items.each() {
                    let mut idx: i32 = self.f().inventory.get().get_last_index_by_id_2(item.get_catalog_id(), &Optional::of(&Some(item.get_noted())));
                    if idx != -1 {
                        let inv_item: Item = self.f().inventory.get().get(idx);
                        let item_def: ItemDefinition = inv_item.get_def(&self.f().player.get().get_world());
                        if item_def.is_null() {
                            return false;
                        }
                        if (item_def.is_stackable() || inv_item.get_noted()) && inv_item.get_amount() < item.get_amount() {
                            return false;
                        }
                        let remove_item: Item = Item::new_4(inv_item.get_catalog_id(), item.get_amount(), inv_item.get_noted(), inv_item.get_item_id());
                        inventory_items.add(&remove_item);
                        continue;
                    }
                    if equipment_items.is_null() {
                        return false;
                    }
                    idx = self.f().equipment.get().search_equipment_for_item(item.get_catalog_id());
                    if idx == -1 {
                        return false;
                    }
                    let equip_item: Item = self.f().equipment.get().get(idx);
                    let item_def: ItemDefinition = equip_item.get_def(&self.f().player.get().get_world());
                    if item_def.is_null() {
                        return false;
                    }
                    if item_def.is_stackable() && equip_item.get_amount() < item.get_amount() {
                        return false;
                    }
                    let remove_item: Item = Item::new_4(equip_item.get_catalog_id(), item.get_amount(), equip_item.get_noted(), equip_item.get_item_id());
                    equipment_items.add(&remove_item);
                }
                for item in inventory_items.each() {
                    self.f().inventory.get().remove(&item, update_client);
                }
                if !equipment_items.is_null() {
                    for item in equipment_items.each() {
                        self.f().equipment.get().remove_3(&item, item.get_amount(), update_client);
                    }
                }
            }
        }
        return true;
    }
}
