// Translated from com.openrsc.server.model.container.ItemContainer by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub ItemContainer(ItemContainerFields): Obj, "com.openrsc.server.model.container.ItemContainer" [] {
        size: i32,
        list: List<Item>,
        listeners: List<ContainerListener>,
        player: Player,
        always_stack: bool,
    }
    methods {
    }
}

impl ItemContainer {
    pub fn new(player: &Player, size: i32, always_stack: bool) -> Self {
        let this = Self::create();
        this.init(player, size, always_stack);
        this
    }
    pub fn init(&self, player: &Player, size: i32, always_stack: bool) {
        self.f().size.set(-1);
        self.f().list.set(Collections::synchronized_list(&List::<Item>::new()));
        self.f().listeners.set(List::<ContainerListener>::new());
        self.f().player.set(player.clone());
        self.f().size.set(size);
        self.f().always_stack.set(always_stack);
    }
    pub fn add(&self, item: &Item) {
        {
            if item.get_amount() <= 0 || self.full() {
                return;
            }
            if item.get_def(&self.f().player.get().get_world()).is_stackable() || self.f().always_stack.get() || item.get_noted() {
                {
                    let mut index: i32 = 0;
                    while index < self.f().list.get().size() {
                        let existing_stack: Item = self.f().list.get().get(index);
                        if item.obj().equals(&existing_stack.obj()) && existing_stack.get_amount() < i32::MAX {
                            existing_stack.get_item_status().set_amount(existing_stack.get_amount() + item.get_amount());
                            self.fire_item_changed(index);
                            return;
                        }
                        index += 1;
                    }
                }
            } else if item.get_amount() > 1 && !item.get_def(&self.f().player.get().get_world()).is_stackable() && !item.get_noted() {
                item.get_item_status().set_amount(1);
            }
            self.f().list.get().add(item);
            self.fire_item_changed(self.f().list.get().size() - 1);
        }
    }
    pub fn count_id(&self, id: i32) -> i32 {
        {
            let mut count: i32 = 0;
            for item in self.f().list.get().each() {
                if item.get_catalog_id() != id {
                    continue;
                }
                let item_amount: i32 = item.get_amount();
                if item_amount > i32::MAX - count {
                    return i32::MAX;
                }
                count += item_amount;
            }
            return count;
        }
        unreachable!()
    }
    pub fn full(&self) -> bool {
        {
            return self.f().list.get().size() >= self.f().size.get();
        }
        unreachable!()
    }
    pub fn get_items(&self) -> List<Item> {
        {
            return self.f().list.get();
        }
        unreachable!()
    }
    pub fn fire_item_changed(&self, slot: i32) {
        {
            for listener in self.f().listeners.get().each() {
                listener.fire_item_changed(slot);
            }
        }
    }
    pub fn fire_items_changed(&self) {
        {
            for listener in self.f().listeners.get().each() {
                listener.fire_items_changed();
            }
        }
    }
    pub fn clear(&self) {
        {
            self.f().list.get().clear();
            self.fire_items_changed();
        }
    }
}
