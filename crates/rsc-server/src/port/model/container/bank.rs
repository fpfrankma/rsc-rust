// Translated from com.openrsc.server.model.container.Bank by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Bank(BankFields): Obj, "com.openrsc.server.model.container.Bank" [] {
        list: List<Item>,
        player: Player,
        bank_presets: Array<BankPreset>,
    }
    methods {
    }
}

impl Bank {
    pub fn new(player: &Player) -> Self {
        let this = Self::create();
        this.init(player);
        this
    }
    pub fn init(&self, player: &Player) {
        self.f().list.set(Collections::synchronized_list(&List::<Item>::new()));
        self.f().player.set(player.clone());
        self.f().bank_presets.set(Array::<BankPreset>::new(BankPreset::PRESET_COUNT));
        {
            let mut i: i32 = 0;
            while i < self.f().bank_presets.get().len() {
                self.f().bank_presets.get().set(i, BankPreset::new(player));
                i += 1;
            }
        }
    }
    pub fn add(&self, item_to_add: &Item) -> bool {
        return self.add_2(item_to_add, true);
    }
    pub fn add_2(&self, item_to_add: &Item, update_client: bool) -> bool {
        let mut item_to_add = item_to_add.clone();
        {
            if item_to_add.get_amount() <= 0 {
                return false;
            }
            let mut existing_stack: Item = null();
            let mut index: i32 = -1;
            for bank_item in self.f().list.get().each() {
                index += 1;
                if bank_item.get_catalog_id() != item_to_add.get_catalog_id() {
                    continue;
                }
                if bank_item.get_amount() == i32::MAX {
                    continue;
                }
                existing_stack = bank_item.clone();
                break;
            }
            if self.f().player.get().get_world().get_player_long(DataConversions::username_to_hash(&self.f().player.get().get_username())).is_null() {
                return false;
            }
            if existing_stack.is_null() {
                if self.f().list.get().size() >= self.f().player.get().get_world().get_max_bank_size() {
                    return false;
                }
                item_to_add = Item::new_int_int(item_to_add.get_catalog_id(), item_to_add.get_amount());
                let item_id: i64 = self.f().player.get().get_world().get_server().get_database().increment_max_item_id(&self.f().player.get());
                item_to_add = Item::new_4(item_to_add.get_catalog_id(), item_to_add.get_amount(), false, item_id);
                self.f().list.get().add(&item_to_add);
                if update_client {
                    ActionSender::update_bank_item(&self.f().player.get(), self.f().list.get().size() - 1, &item_to_add, item_to_add.get_amount());
                }
            } else {
                let remaining_size: i32 = i32::MAX - existing_stack.get_amount();
                if remaining_size >= item_to_add.get_amount() {
                    existing_stack.change_amount(item_to_add.get_amount());
                    if update_client {
                        ActionSender::update_bank_item(&self.f().player.get(), index, &existing_stack, existing_stack.get_amount());
                    }
                } else {
                    existing_stack.set_amount(i32::MAX);
                    item_to_add = Item::new_int_int(item_to_add.get_catalog_id(), item_to_add.get_amount() - remaining_size);
                    let item_id: i64 = self.f().player.get().get_world().get_server().get_database().increment_max_item_id(&self.f().player.get());
                    item_to_add = Item::new_4(item_to_add.get_catalog_id(), item_to_add.get_amount(), false, item_id);
                    self.f().list.get().add(&item_to_add);
                    if update_client {
                        ActionSender::update_bank_item(&self.f().player.get(), index, &existing_stack, i32::MAX);
                        ActionSender::update_bank_item(&self.f().player.get(), self.f().list.get().size() - 1, &item_to_add, item_to_add.get_amount());
                    }
                }
            }
            return true;
        }
        unreachable!()
    }
    pub fn remove(&self, item: &Item, update_client: bool) -> bool {
        return self.remove_3(item.get_catalog_id(), item.get_amount(), update_client);
    }
    pub fn remove_3(&self, catalog_id: i32, amount: i32, update_client: bool) -> bool {
        {
            if self.f().player.get().get_world().get_player_long(DataConversions::username_to_hash(&self.f().player.get().get_username())).is_null() {
                return false;
            }
            let mut bank_item_index: i32 = 0;
            let mut bank_item: Item = null();
            {
                bank_item_index = self.f().list.get().size() - 1;
                while bank_item_index >= 0 {
                    let item: Item = self.f().list.get().get(bank_item_index);
                    if item.get_catalog_id() == catalog_id {
                        bank_item = item.clone();
                        break;
                    }
                    bank_item_index -= 1;
                }
            }
            if bank_item.is_null() {
                return false;
            }
            let amount_to_remove: i32 = i32::min(amount, bank_item.get_amount());
            if amount_to_remove == bank_item.get_amount() {
                self.f().list.get().remove_at(bank_item_index);
                if update_client {
                    ActionSender::update_bank_item(&self.f().player.get(), bank_item_index, &bank_item, 0);
                }
            } else {
                bank_item.set_amount(bank_item.get_amount() - amount_to_remove);
                if update_client {
                    ActionSender::update_bank_item(&self.f().player.get(), bank_item_index, &bank_item, bank_item.get_amount());
                }
            }
            return true;
        }
        unreachable!()
    }
    pub fn can_hold(&self, item: &Item) -> bool {
        {
            return self.get_player().get_world().get_max_bank_size() - self.f().list.get().size() >= self.get_required_slots(item);
        }
        unreachable!()
    }
    pub fn contains(&self, i: &Item) -> bool {
        {
            return self.f().list.get().contains(i);
        }
        unreachable!()
    }
    pub fn count_id(&self, catalog_id: i32) -> i32 {
        {
            let mut ret: i32 = 0;
            for i in self.f().list.get().each() {
                if i.get_catalog_id() == catalog_id {
                    let amount: i32 = i.get_amount();
                    if amount > i32::MAX - ret {
                        return i32::MAX;
                    }
                    ret += amount;
                }
            }
            return ret;
        }
        unreachable!()
    }
    pub fn full(&self) -> bool {
        {
            return self.f().list.get().size() >= self.get_player().get_world().get_max_bank_size();
        }
        unreachable!()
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
    pub fn get_items(&self) -> List<Item> {
        {
            return self.f().list.get();
        }
        unreachable!()
    }
    pub fn get_required_slots(&self, item: &Item) -> i32 {
        {
            for bank_item in self.f().list.get().each() {
                if bank_item.get_catalog_id() != item.get_catalog_id() {
                    continue;
                }
                if bank_item.get_amount() == i32::MAX {
                    continue;
                }
                let remaining_size: i32 = i32::MAX - bank_item.get_amount();
                return if remaining_size < item.get_amount() { 1 } else { 0 };
            }
            return 1;
        }
        unreachable!()
    }
    pub fn has_item_id(&self, id: i32) -> bool {
        {
            for i in self.f().list.get().each() {
                if i.get_catalog_id() == id {
                    return true;
                }
            }
            return false;
        }
        unreachable!()
    }
    pub fn size(&self) -> i32 {
        {
            return self.f().list.get().size();
        }
        unreachable!()
    }
    pub fn deposit_all_from_inventory(&self) {
        {
            {
                let result1: Result<Flow<()>, Throwable> = attempt(|| {
                    {
                        let mut i: i32 = self.f().player.get().get_carried_items().get_inventory().get_items().size();
                        while ({ let was = i; i -= 1; was }) > 0 {
                            let item: Item = self.f().player.get().get_carried_items().get_inventory().get_items().get(i);
                            self.deposit_item_from_inventory(item.get_catalog_id(), item.get_amount(), Some(true));
                        }
                    }
                    Flow::Next
                });
                match result1 {
                    Ok(Flow::Next) => {}
                    Ok(_) => unreachable!(),
                    Err(thrown) => {
                        {
                            let ex = thrown;
                        }
                    }
                }
            }
        }
    }
    pub fn deposit_all_from_equipment(&self) {
        {
            {
                let result1: Result<Flow<()>, Throwable> = attempt(|| {
                    for slot in 0..Equipment::SLOT_COUNT {
                        let item: Item = self.f().player.get().get_carried_items().get_equipment().get(slot);
                        if item.is_null() || item.get_catalog_id() == ItemId::NOTHING.id() {
                            continue;
                        }
                        let uer: UnequipRequest = UnequipRequest::new_4(&self.f().player.get(), &item, UnequipRequestRequestType::FROM_BANK, Some(false));
                        uer.f().equipment_slot.set(EquipmentEquipmentSlot::get(slot));
                        if !self.f().player.get().get_carried_items().get_equipment().unequip_item(&uer) {
                            self.f().player.get().message(&cat!("Failed to bank: ", item.get_def(&self.f().player.get().get_world()).get_name()));
                            return Flow::Return(());
                        }
                    }
                    Flow::Next
                });
                match result1 {
                    Ok(Flow::Next) => {}
                    Ok(Flow::Return(value)) => {
                        return;
                    }
                    Ok(_) => unreachable!(),
                    Err(thrown) => {
                        {
                            let ex = thrown;
                        }
                    }
                }
            }
        }
    }
    pub fn withdraw_item_to_inventory(&self, catalog_id: Option<i32>, requested_amount: Option<i32>, wants_notes: Option<bool>) {
        self.withdraw_item_to_inventory_4(catalog_id, requested_amount, wants_notes, true);
    }
    pub fn withdraw_item_to_inventory_4(&self, catalog_id: Option<i32>, requested_amount: Option<i32>, wants_notes: Option<bool>, update_client: bool) {
        {
            {
                if self.f().list.get().is_empty() {
                    return;
                }
                let mut bank_item: Item = null();
                {
                    let mut i: i32 = self.f().list.get().size() - 1;
                    while i >= 0 {
                        let item: Item = self.f().list.get().get(i);
                        if item.get_catalog_id() == catalog_id.unwrap() {
                            bank_item = item.clone();
                            break;
                        }
                        i -= 1;
                    }
                }
                if bank_item.is_null() {
                    return;
                }
                let mut amount_to_withdraw: i32 = i32::min(requested_amount.unwrap(), bank_item.get_amount());
                let item_def: ItemDefinition = bank_item.get_def(&self.f().player.get().get_world());
                if item_def.is_null() {
                    return;
                }
                let withdraw_noted: bool = wants_notes.unwrap() && item_def.is_noteable();
                let required_inventory_slots: i32 = self.f().player.get().get_carried_items().get_inventory().get_required_slots_3(bank_item.get_catalog_id(), amount_to_withdraw, withdraw_noted);
                let free_inventory_slots: i32 = self.f().player.get().get_carried_items().get_inventory().get_free_slots();
                let mut limited_slots: bool = false;
                if required_inventory_slots > free_inventory_slots {
                    if item_def.is_stackable() || withdraw_noted {
                        self.f().player.get().message(&s("You don't have room to hold everything!"));
                        return;
                    }
                    amount_to_withdraw = free_inventory_slots;
                    limited_slots = true;
                }
                let item: Item = Item::new_4(bank_item.get_catalog_id(), amount_to_withdraw, withdraw_noted, bank_item.get_item_id());
                self.add_to_inventory(&item, &item_def, amount_to_withdraw, update_client);
                if limited_slots && requested_amount.unwrap() > amount_to_withdraw {
                    self.f().player.get().message(&s("You don't have room to hold everything!"));
                }
                let result2: Result<Flow<()>, Throwable> = attempt(|| {
                    if !self.remove(&item, update_client) {
                        self.remove_from_inventory(&item, &item_def, amount_to_withdraw, update_client);
                    }
                    Flow::Next
                });
                match result2 {
                    Ok(Flow::Next) => {}
                    Ok(_) => unreachable!(),
                    Err(thrown) => {
                        {
                            let e = thrown;
                            self.remove_from_inventory(&item, &item_def, amount_to_withdraw, update_client);
                        }
                    }
                }
            }
        }
    }
    pub fn deposit_item_from_inventory(&self, catalog_id: i32, requested_amount: i32, update_client: Option<bool>) {
        let mut requested_amount = requested_amount;
        {
            let items: List<Item> = self.f().player.get().get_carried_items().get_inventory().get_items();
            {
                requested_amount = i32::min(requested_amount, self.f().player.get().get_carried_items().get_inventory().count_id_2(catalog_id, &Optional::<Option<bool>>::empty()));
                if requested_amount <= 0 {
                    if catalog_id == 1030 {
                        self.f().player.get().player_server_message(MessageType::QUEST, &s("Try using the note on the Banker instead."));
                    }
                    return;
                }
                let deposit_item: Item = self.f().player.get().get_carried_items().get_inventory().get(self.f().player.get().get_carried_items().get_inventory().get_last_index_by_id(catalog_id));
                if deposit_item.is_null() {
                    return;
                }
                let mut item_to_add_catalog_id: i32 = deposit_item.get_catalog_id();
                let mut item_to_add_amount: i32 = requested_amount;
                let item_to_add: Item = Item::new_int_int(item_to_add_catalog_id, item_to_add_amount);
                if !self.can_hold(&item_to_add) {
                    self.f().player.get().message(&s("You don't have room for that in your bank"));
                    return;
                }
                if !self.add_2(&item_to_add, update_client.unwrap()) {
                    return;
                }
                let deposit_def: ItemDefinition = deposit_item.get_def(&self.f().player.get().get_world());
                if deposit_def.is_null() {
                    return;
                }
                self.remove_from_inventory(&deposit_item, &deposit_def, requested_amount, update_client.unwrap());
            }
        }
    }
    pub fn add_to_inventory(&self, item: &Item, def: &ItemDefinition, requested_amount: i32, update_client: bool) {
        let mut item = item.clone();
        if def.is_stackable() || item.get_noted() {
            item = Item::new_3(item.get_catalog_id(), requested_amount, item.get_noted());
            if !self.f().player.get().get_carried_items().get_inventory().can_hold(&item) {
                self.f().player.get().message(&s("You don't have room to hold everything!"));
                return;
            }
            if !self.f().player.get().get_carried_items().get_inventory().add_2(&item, update_client).unwrap() {
                if self.f().player.get().get_client_limitations().f().max_item_id.get() < item.get_catalog_id() {
                    return;
                }
                self.add(&item);
            }
        } else {
            for i in 1..=requested_amount {
                item = Item::new_3(item.get_catalog_id(), 1, item.get_noted());
                if !self.f().player.get().get_carried_items().get_inventory().can_hold(&item) {
                    self.f().player.get().message(&s("You don't have room to hold everything!"));
                    return;
                }
                if !self.f().player.get().get_carried_items().get_inventory().add_2(&item, update_client).unwrap() {
                    if self.f().player.get().get_client_limitations().f().max_item_id.get() < item.get_catalog_id() {
                        break;
                    }
                    self.add(&item);
                    break;
                }
            }
        }
    }
    pub fn remove_from_inventory(&self, item: &Item, def: &ItemDefinition, requested_amount: i32, update_client: bool) {
        let mut item = item.clone();
        let mut slot_amount: i32 = 1;
        if def.is_stackable() || item.get_noted() {
            slot_amount = i32::min(requested_amount, item.get_amount());
        }
        item = Item::new_4(item.get_catalog_id(), slot_amount, item.get_noted(), item.get_item_id());
        if self.f().player.get().get_carried_items().get_inventory().remove(&item, update_client) == -1 {
            return;
        }
        if slot_amount < requested_amount {
            item = self.f().player.get().get_carried_items().get_inventory().get(self.f().player.get().get_carried_items().get_inventory().get_last_index_by_id(item.get_catalog_id()));
            self.remove_from_inventory(&item, def, requested_amount - slot_amount, update_client);
        }
    }
    pub fn get_player(&self) -> Player {
        return self.f().player.get();
    }
    pub fn get_bank_preset(&self, slot: i32) -> BankPreset {
        return self.f().bank_presets.get().at(slot);
    }
}
