// Translated from com.openrsc.server.model.container.Inventory by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Inventory(InventoryFields): Obj, "com.openrsc.server.model.container.Inventory" [] {
        list: List<Item>,
        player: Player,
    }
    methods {
    }
}

impl Inventory {
    pub const MAX_SIZE: i32 = 30;
    pub fn new(player: &Player, inventory: &Array<PlayerInventory>) -> Self {
        let this = Self::create();
        this.init(player, inventory);
        this
    }
    pub fn init(&self, player: &Player, inventory: &Array<PlayerInventory>) {
        self.f().list.set(Collections::synchronized_list(&List::<Item>::new()));
        self.f().player.set(player.clone());
        {
            let mut i: i32 = 0;
            while i < inventory.len() {
                let item: Item = Item::new_long_itemstatus(inventory.at(i).f().item_id.get(), &inventory.at(i).f().item.get().get_item_status());
                let item_def: ItemDefinition = item.get_def(&player.get_world());
                if item.is_wieldable(&player.get_world()) && inventory.at(i).f().item.get().is_wielded() {
                    if !item_def.is_null() {
                        item.get_item_status().set_wielded(true);
                        player.update_worn_items_4(item_def.get_wield_position(), item_def.get_appearance_id(), item_def.get_wearable_id(), true);
                    }
                }
                self.f().list.get().add(&item);
                i += 1;
            }
        }
    }
    pub fn get_items(&self) -> List<Item> {
        {
            return self.f().list.get();
        }
        unreachable!()
    }
    pub fn iterator(&self) -> Iter<Item> {
        {
            return self.f().list.get().iterator();
        }
        unreachable!()
    }
    pub fn add(&self, item: &Item) -> Option<bool> {
        return self.add_2(item, true);
    }
    pub fn add_2(&self, item_to_add: &Item, send_inventory: bool) -> Option<bool> {
        let mut item_to_add = item_to_add.clone();
        {
            let maxstack: i32 = i32::MAX;
            if item_to_add.get_amount() <= 0 {
                return Some(false);
            }
            let item_def: ItemDefinition = item_to_add.get_def(&self.f().player.get().get_world());
            if item_def.is_null() {
                if self.f().player.get().is_event() {
                    self.f().player.get().message(&cat!("Item def doesn't exist for item ", item_to_add.get_item_id()));
                }
                return Some(false);
            }
            if 1289 < item_to_add.get_catalog_id() {
                if self.f().player.get().is_event() {
                    self.f().player.get().message(&cat!("World doesn't allow itemid ", item_to_add.get_catalog_id(), "; only allows up to ", 1289));
                }
                return Some(false);
            }
            if self.f().player.get().get_world().get_player_long(DataConversions::username_to_hash(&self.f().player.get().get_username())).is_null() {
                return Some(false);
            }
            if self.f().player.get().get_client_limitations().f().max_item_id.get() < item_to_add.get_catalog_id() {
                self.f().player.get().message(&cat!("Your client could not receive ", item_to_add.get_def(&self.f().player.get().get_world()).get_name(), ", it drops to the ground!"));
                self.f().player.get().get_world().register_item_2(&GroundItem::new_world_int_int_int_int_player_boolean(&self.f().player.get().get_world(), item_to_add.get_catalog_id(), self.f().player.get().get_x(), self.f().player.get().get_y(), item_to_add.get_amount(), &self.f().player.get(), item_to_add.get_noted()), 640 * 150);
                return Some(false);
            }
            let mut existing_stack: Item = null();
            let mut index: i32 = -1;
            if item_def.is_stackable() || item_to_add.get_noted() {
                for inventory_item in self.f().list.get().each() {
                    index += 1;
                    if inventory_item.get_catalog_id() != item_to_add.get_catalog_id() {
                        continue;
                    }
                    if item_to_add.get_noted() != inventory_item.get_noted() {
                        continue;
                    }
                    if inventory_item.get_amount() == maxstack {
                        continue;
                    }
                    existing_stack = inventory_item.clone();
                    break;
                }
            }
            if existing_stack.is_null() {
                item_to_add = Item::new_3(item_to_add.get_catalog_id(), item_to_add.get_amount(), item_to_add.get_noted());
                if self.f().list.get().size() >= Inventory::MAX_SIZE {
                    self.f().player.get().get_world().register_item_2(&GroundItem::new_world_int_int_int_int_player_boolean(&self.f().player.get().get_world(), item_to_add.get_catalog_id(), self.f().player.get().get_x(), self.f().player.get().get_y(), item_to_add.get_amount(), &self.f().player.get(), item_to_add.get_noted()), 640 * 150);
                    return Some(false);
                }
                let item_id: i64 = self.f().player.get().get_world().get_server().get_database().increment_max_item_id(&self.f().player.get());
                item_to_add = Item::new_4(item_to_add.get_catalog_id(), item_to_add.get_amount(), item_to_add.get_noted(), item_id);
                self.f().list.get().add(&item_to_add);
                if send_inventory {
                    ActionSender::send_inventory_update_item(&self.f().player.get(), self.f().list.get().size() - 1);
                }
            } else {
                let remaining_size: i32 = maxstack - existing_stack.get_amount();
                if remaining_size >= item_to_add.get_amount() {
                    existing_stack.change_amount(item_to_add.get_amount());
                    if send_inventory {
                        ActionSender::send_inventory_update_item(&self.f().player.get(), index);
                    }
                } else {
                    item_to_add = Item::new_int_int(item_to_add.get_catalog_id(), item_to_add.get_amount() - remaining_size);
                    if self.f().list.get().size() >= Inventory::MAX_SIZE {
                        self.f().player.get().get_world().register_item_2(&GroundItem::new_world_int_int_int_int_player_boolean(&self.f().player.get().get_world(), item_to_add.get_catalog_id(), self.f().player.get().get_x(), self.f().player.get().get_y(), item_to_add.get_amount(), &self.f().player.get(), item_to_add.get_noted()), 640 * 150);
                        return Some(false);
                    }
                    existing_stack.set_amount(maxstack);
                    let item_id: i64 = self.f().player.get().get_world().get_server().get_database().increment_max_item_id(&self.f().player.get());
                    item_to_add = Item::new_4(item_to_add.get_catalog_id(), item_to_add.get_amount(), item_to_add.get_noted(), item_id);
                    self.f().list.get().add(&item_to_add);
                    ActionSender::send_inventory_update_item(&self.f().player.get(), index);
                    ActionSender::send_inventory_update_item(&self.f().player.get(), self.f().list.get().size() - 1);
                }
            }
            return Some(true);
        }
        unreachable!()
    }
    pub fn remove(&self, item: &Item, send_inventory: bool) -> i64 {
        return self.remove_3(item, send_inventory, false);
    }
    pub fn remove_3(&self, item: &Item, send_inventory: bool, bypass_item_id: bool) -> i64 {
        {
            if self.f().list.get().is_empty() {
                return -1;
            }
            let catalog_id: i32 = item.get_catalog_id();
            let amount: i32 = item.get_amount();
            let item_id: i64 = item.get_item_id();
            if item_id == -1 {
                return -1;
            }
            let size: i32 = self.f().list.get().size();
            let iterator: Iter<Item> = self.f().list.get().list_iterator(size);
            let mut continue_removal: bool = bypass_item_id;
            let mut amount_to_remove: i32 = amount;
            {
                let mut index: i32 = size - 1;
                while iterator.has_previous() {
                    'step1: {
                        let inventory_item: Item = iterator.previous();
                        if inventory_item.get_item_id() != item_id && !continue_removal || continue_removal && (inventory_item.get_catalog_id() != catalog_id || inventory_item.get_noted() != item.get_noted()) {
                            break 'step1;
                        }
                        let inventory_def: ItemDefinition = inventory_item.get_def(&self.f().player.get().get_world());
                        if inventory_def.is_null() {
                            break 'step1;
                        }
                        if inventory_def.is_stackable() || inventory_item.get_noted() {
                            if inventory_item.get_amount() < amount_to_remove {
                                amount_to_remove -= inventory_item.get_amount();
                                iterator.remove_last();
                                if send_inventory {
                                    ActionSender::send_remove_item(&self.f().player.get(), index);
                                }
                                continue_removal = true;
                            } else if inventory_item.get_amount() == amount_to_remove {
                                amount_to_remove -= inventory_item.get_amount();
                                iterator.remove_last();
                                if send_inventory {
                                    ActionSender::send_remove_item(&self.f().player.get(), index);
                                }
                                continue_removal = amount_to_remove > 0;
                            } else {
                                inventory_item.change_amount(-amount_to_remove);
                                amount_to_remove = 0;
                                if send_inventory {
                                    ActionSender::send_inventory_update_item(&self.f().player.get(), index);
                                }
                                continue_removal = false;
                            }
                        } else {
                            if inventory_item.is_wielded() {
                                self.f().player.get().get_carried_items().get_equipment().unequip_item(&UnequipRequest::new_4(&self.f().player.get(), &inventory_item, UnequipRequestRequestType::FROM_INVENTORY, Some(false)));
                            }
                            amount_to_remove -= inventory_item.get_amount();
                            iterator.remove_last();
                            if send_inventory {
                                ActionSender::send_remove_item(&self.f().player.get(), index);
                            }
                            continue_removal = amount_to_remove > 0;
                        }
                        if !continue_removal {
                            return inventory_item.get_item_id();
                        }
                    }
                    index -= 1;
                }
            }
            if continue_removal {
                return -1;
            }
        }
        return -1;
    }
    pub fn drop_on_death(&self, mob: &Mob) {
        let death_items_map: Map<Option<i32>, List<Item>> = Map::<Option<i32>, List<Item>>::sorted_down();
        let death_items_list: List<Item> = List::<Item>::new();
        let mut key: Option<i32> = null();
        let mut value: List<Item> = null();
        let mut def: ItemDefinition = null();
        for item in self.get_items().each() {
            def = item.get_def(&self.f().player.get().get_world());
            key = Some(if def.is_stackable() || item.get_noted() { -1 } else { def.get_default_price() });
            value = death_items_map.get_or_default(&key, &List::<Item>::new());
            value.add(&item);
            death_items_map.put(&key, &value);
        }
        death_items_map.values().for_each(|list: &List<Item>| {
            list.sort(|c1: &Item, c2: &Item| {
                if c1.get_catalog_id() != c2.get_catalog_id() {
                    return c1.get_catalog_id() - c2.get_catalog_id();
                }
                return c1.get_amount() - c2.get_amount();
            });
            death_items_list.add_all(list);
        });
        death_items_map.clear();
        let iterator: Iter<Item> = death_items_list.iterator();
        if !self.f().player.get().is_skulled() {
            {
                let mut items: i32 = 1;
                while items <= 3 && iterator.has_next() {
                    if iterator.next().get_def(&self.f().player.get().get_world()).is_stackable() {
                        iterator.previous();
                        break;
                    }
                    items += 1;
                }
            }
        }
        if self.f().player.get().get_prayers().is_prayer_activated(Prayers::PROTECT_ITEMS) && iterator.has_next() {
            if iterator.next().get_def(&self.f().player.get().get_world()).is_stackable() {
                iterator.previous();
            }
        }
        let death_log: DeathLog = DeathLog::new(&self.f().player.get(), mob, false);
        while iterator.has_next() {
            let mut item: Item = iterator.next();
            item = Item::new_3(item.get_catalog_id(), item.get_amount(), item.get_noted());
            if self.f().player.get().get_carried_items().remove_item_boolean(&item, false) == -1 {
                continue;
            }
            death_log.add_dropped_item(&item);
            if item.get_def(&self.f().player.get().get_world()).is_untradable() {
                let ground_item: GroundItem = GroundItem::new_world_int_int_int_int_player_boolean(&self.f().player.get().get_world(), item.get_catalog_id(), self.f().player.get().get_x(), self.f().player.get().get_y(), item.get_amount(), &self.f().player.get(), item.get_noted());
                self.f().player.get().get_world().register_item_2(&ground_item, 640 * 1000);
                continue;
            }
            if mob.is_null() || mob.is_npc() {
                let ground_item: GroundItem = GroundItem::new_world_int_int_int_int_player_boolean(&self.f().player.get().get_world(), item.get_catalog_id(), self.f().player.get().get_x(), self.f().player.get().get_y(), item.get_amount(), &null(), item.get_noted());
                self.f().player.get().get_world().register_item_2(&ground_item, 640 * 1000);
                ground_item.set_attribute(&s("killedByMob"), &self.f().player.get().get_username_hash().obj());
                continue;
            }
            let player_mob: Player = mob.cast::<Player>();
            let drop_owner: Player = if player_mob.get_iron_man() == IronmanMode::None.id() { player_mob.clone() } else { self.f().player.get() };
            let ground_item: GroundItem = GroundItem::new_world_int_int_int_int_player_boolean(&self.f().player.get().get_world(), item.get_catalog_id(), self.f().player.get().get_x(), self.f().player.get().get_y(), item.get_amount(), &drop_owner, item.get_noted());
            ground_item.set_attribute(&s("playerKill"), &Object::from(true));
            ground_item.set_attribute(&s("killerHash"), &player_mob.get_username_hash().obj());
            self.f().player.get().get_world().register_item_2(&ground_item, 640 * 1000);
        }
        death_log.build();
        if self.f().player.get().get_quest_stage(ServerConstantsQuests::FAMILY_CREST) == -1 {
            if self.f().player.get().get_cache().has_key(&s("famcrest_gauntlets")) {
                let item_id: i32 = Gauntlets::get_by_id(Some(self.f().player.get().get_cache().get_int(&s("famcrest_gauntlets")))).catalog_id();
                if !self.f().player.get().get_bank().has_item_id(item_id) && !self.f().player.get().get_carried_items().has_catalog_id(item_id) {
                    self.add_2(&Item::new_int_int(item_id, 1), false);
                }
            } else {
                self.f().player.get().set_suspicious_player(true, &s("Missing famcrest_gauntlets cache key but quest is completed."));
            }
        }
        ActionSender::send_inventory(&self.f().player.get());
        ActionSender::send_equipment_stats(&self.f().player.get());
        self.f().player.get().get_update_flags().set_appearance_changed(true);
    }
    pub fn get(&self, index: i32) -> Item {
        {
            if index < 0 || index >= self.f().list.get().size() {
                return null();
            }
            return self.f().list.get().get(index);
        }
        unreachable!()
    }
    pub fn get_item(&self, item: &Item) -> Item {
        {
            {
                let mut index: i32 = self.f().list.get().size() - 1;
                while index >= 0 {
                    if self.f().list.get().get(index).obj().equals(&item.obj()) && self.f().list.get().get(index).get_amount() >= item.get_amount() {
                        return self.f().list.get().get(index);
                    }
                    index -= 1;
                }
            }
        }
        return null();
    }
    pub fn contains(&self, i: &Item) -> bool {
        return self.has_catalog_id(i.get_catalog_id());
    }
    pub fn count_id(&self, id: i32) -> i32 {
        return self.count_id_2(id, &Optional::of(&Some(false)));
    }
    pub fn count_id_2(&self, id: i32, noted: &Optional<Option<bool>>) -> i32 {
        {
            let mut temp: i32 = 0;
            for i in self.f().list.get().each() {
                if i.get_catalog_id() == id && (!noted.is_present() || i.get_noted() == noted.get().unwrap()) {
                    let amount: i32 = i.get_amount();
                    if amount > i32::MAX - temp {
                        return i32::MAX;
                    }
                    temp += amount;
                }
            }
            return temp;
        }
        unreachable!()
    }
    pub fn get_last_index_by_id(&self, id: i32) -> i32 {
        return self.get_last_index_by_id_2(id, &Optional::<Option<bool>>::empty());
    }
    pub fn get_last_index_by_id_2(&self, id: i32, want_noted: &Optional<Option<bool>>) -> i32 {
        {
            {
                let mut index: i32 = self.f().list.get().size() - 1;
                while index >= 0 {
                    let item: Item = self.f().list.get().get(index);
                    if item.get_catalog_id() == id && (!want_noted.is_present() || item.get_noted() == want_noted.get().unwrap()) {
                        return index;
                    }
                    index -= 1;
                }
            }
        }
        return -1;
    }
    pub fn has_in_inventory(&self, id: i32) -> bool {
        {
            for i in self.f().list.get().each() {
                if i.get_catalog_id() == id {
                    return true;
                }
            }
        }
        return false;
    }
    pub fn has_catalog_id(&self, id: i32) -> bool {
        {
            for i in self.f().list.get().each() {
                if i.get_catalog_id() == id {
                    return true;
                }
            }
        }
        return false;
        unreachable!()
    }
    pub fn has_catalog_id_2(&self, id: i32, noted: bool) -> bool {
        {
            for i in self.f().list.get().each() {
                if i.get_catalog_id() == id && i.get_noted() == noted {
                    return true;
                }
            }
        }
        return false;
        unreachable!()
    }
    pub fn can_hold_2(&self, item_catelog_id: i32, amount: i32) -> bool {
        {
            return Inventory::MAX_SIZE - self.f().list.get().size() >= self.get_required_slots_3(item_catelog_id, amount, false);
        }
        unreachable!()
    }
    pub fn can_hold(&self, item: &Item) -> bool {
        {
            return Inventory::MAX_SIZE - self.f().list.get().size() >= self.get_required_slots(item);
        }
        unreachable!()
    }
    pub fn full(&self) -> bool {
        {
            return self.f().list.get().size() >= Inventory::MAX_SIZE;
        }
        unreachable!()
    }
    pub fn get_freed_slots(&self, item: &Item) -> i32 {
        return if (item.get_def(&self.f().player.get().get_world()).is_stackable() || item.get_noted()) && self.count_id_2(item.get_catalog_id(), &Optional::of(&Some(item.get_noted()))) > item.get_amount() { 0 } else { 1 };
    }
    pub fn get_freed_slots_list(&self, items: &List<Item>) -> i32 {
        let mut freed_slots: i32 = 0;
        for item in items.each() {
            freed_slots += self.get_freed_slots(&item);
        }
        return freed_slots;
    }
    pub fn get_required_slots(&self, item: &Item) -> i32 {
        return self.get_required_slots_3(item.get_catalog_id(), item.get_amount(), item.get_noted());
    }
    pub fn get_required_slots_3(&self, item_catalog_id: i32, item_amount: i32, is_noted: bool) -> i32 {
        {
            let max_item_stack: i32 = i32::MAX;
            let item_def: ItemDefinition = self.f().player.get().get_world().get_server().get_entity_handler().get_item_def(item_catalog_id);
            if item_def.is_null() {
                return max_item_stack;
            }
            if !item_def.is_stackable() && !is_noted {
                return item_amount;
            }
            for inventory_item in self.f().list.get().each() {
                if inventory_item.get_catalog_id() == item_catalog_id && inventory_item.get_noted() == is_noted && inventory_item.get_amount() != max_item_stack {
                    return if item_amount > max_item_stack - inventory_item.get_amount() { 1 } else { 0 };
                }
            }
            return 1;
        }
        unreachable!()
    }
    pub fn get_required_slots_list(&self, items: &List<Item>) -> i32 {
        let mut required_slots: i32 = 0;
        for item in items.each() {
            required_slots += self.get_required_slots(&item);
        }
        return required_slots;
    }
    pub fn size(&self) -> i32 {
        {
            return self.f().list.get().size();
        }
        unreachable!()
    }
    pub fn get_free_slots(&self) -> i32 {
        return Inventory::MAX_SIZE - self.size();
    }
}
