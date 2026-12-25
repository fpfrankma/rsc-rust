// Translated from com.openrsc.server.model.container.Item by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Item(ItemFields): Obj, "com.openrsc.server.model.container.Item" [] {
        attributes: Map<Str, Object>,
        item_status: ItemStatus,
        item_id: i64,
    }
    methods {
        EQUALS: fn(&Obj, &Object) -> bool = |this, o| Item::of(this).equals(o);
        TO_STRING: fn(&Obj) -> Str = |this| Item::of(this).to_string();
        COMPARE_TO: fn(&Obj, &Obj) -> i32 = |this, other| Item::of(this).compare_to(Item::of(other));
    }
}

impl Item {
    pub const ITEM_ID_UNASSIGNED: i32 = -1;
    pub fn new(catalog_id: i32) -> Self {
        let this = Self::create();
        this.init(catalog_id);
        this
    }
    pub fn init(&self, catalog_id: i32) {
        self.init_3(catalog_id, 1, false);
    }
    pub fn new_int_int(catalog_id: i32, amount: i32) -> Self {
        let this = Self::create();
        this.init_int_int(catalog_id, amount);
        this
    }
    pub fn init_int_int(&self, catalog_id: i32, amount: i32) {
        self.init_3(catalog_id, amount, false);
    }
    pub fn new_3(catalog_id: i32, amount: i32, noted: bool) -> Self {
        let this = Self::create();
        this.init_3(catalog_id, amount, noted);
        this
    }
    pub fn init_3(&self, catalog_id: i32, amount: i32, noted: bool) {
        self.init_4(catalog_id, amount, noted, Item::ITEM_ID_UNASSIGNED as i64);
    }
    pub fn new_4(catalog_id: i32, amount: i32, noted: bool, item_id: i64) -> Self {
        let this = Self::create();
        this.init_4(catalog_id, amount, noted, item_id);
        this
    }
    pub fn init_4(&self, catalog_id: i32, amount: i32, noted: bool, item_id: i64) {
        self.f().attributes.set(Map::<Str, Object>::new());
        self.f().item_status.set(ItemStatus::new());
        self.f().item_status.get().set_catalog_id(catalog_id);
        self.f().item_status.get().set_amount(amount);
        self.f().item_status.get().set_noted(noted);
        self.f().item_status.get().set_durability(100);
        self.f().item_id.set(item_id);
    }
    pub fn new_long_itemstatus(item_id: i64, item_status: &ItemStatus) -> Self {
        let this = Self::create();
        this.init_long_itemstatus(item_id, item_status);
        this
    }
    pub fn init_long_itemstatus(&self, item_id: i64, item_status: &ItemStatus) {
        self.f().attributes.set(Map::<Str, Object>::new());
        self.f().item_id.set(item_id);
        self.f().item_status.set(item_status.clone());
    }
    pub fn equals(&self, o: &Object) -> bool {
        if o.is::<Item>() {
            let item: Item = o.cast::<Item>();
            return item.get_catalog_id() == self.get_catalog_id() && item.get_noted() == self.get_noted();
        }
        return false;
    }
    pub fn to_string(&self) -> Str {
        return cat!("Item(", self.get_catalog_id(), ", ", self.get_amount(), ", ", self.get_noted(), ")");
    }
    pub fn set_item_id(&self, item_id: i64) {
        self.f().item_id.set(item_id);
    }
    pub fn set_amount(&self, amount: i32) {
        self.f().item_status.get().set_amount(amount);
    }
    pub fn change_amount(&self, delta: i32) {
        self.set_amount(self.get_amount() + delta);
    }
    pub fn set_wielded(&self, wielded: bool) {
        self.f().item_status.get().set_wielded(wielded);
    }
    pub fn get_item_id(&self) -> i64 {
        return self.f().item_id.get();
    }
    pub fn get_item_status(&self) -> ItemStatus {
        return self.f().item_status.get();
    }
    pub fn get_catalog_id(&self) -> i32 {
        return self.f().item_status.get().get_catalog_id();
    }
    pub fn get_catalog_id_authentic_noting(&self, max_item_id: i32, world: &World) -> i32 {
        if self.get_noted() {
            if max_item_id >= ItemId::SHANTAY_DESERT_PASS.id() {
                return ItemId::SHANTAY_DESERT_PASS.id();
            }
            return ItemId::BRONZE_ARROWS.id();
        } else {
            if self.get_catalog_id() <= max_item_id {
                return self.get_catalog_id();
            }
            if self.get_def(world).is_stackable() || self.get_noted() {
                return ItemId::BRONZE_ARROWS.id();
            } else {
                return ItemId::IRON_MACE.id();
            }
        }
        unreachable!()
    }
    pub fn get_safe_item_id(&self, player: &Player) -> i32 {
        let mut safe_id: i32 = 0;
        safe_id = self.get_catalog_id_authentic_noting(player.get_client_limitations().f().max_item_id.get(), &player.get_world());
        return safe_id;
    }
    pub fn get_amount(&self) -> i32 {
        return self.f().item_status.get().get_amount();
    }
    pub fn get_noted(&self) -> bool {
        return self.f().item_status.get().get_noted();
    }
    pub fn is_wielded(&self) -> bool {
        return self.f().item_status.get().is_wielded();
    }
    pub fn compare_to(&self, item: &Item) -> i32 {
        return item.get_catalog_id() - self.get_catalog_id();
    }
    pub fn eating_heals(&self, world: &World) -> i32 {
        if !self.is_edible(world) {
            return 0;
        }
        return world.get_server().get_entity_handler().get_item_edible_heals(self.get_catalog_id());
    }
    pub fn can_level_dependent_heal(&self, world: &World) -> bool {
        if !self.is_edible(world) {
            return false;
        }
        return false;
    }
    pub fn get_cooking_def(&self, world: &World) -> ItemCookingDef {
        return world.get_server().get_entity_handler().get_item_cooking_def(self.get_catalog_id());
    }
    pub fn get_def(&self, world: &World) -> ItemDefinition {
        return world.get_server().get_entity_handler().get_item_def(self.get_catalog_id());
    }
    pub fn get_smelting_def(&self, world: &World) -> ItemSmeltingDef {
        return world.get_server().get_entity_handler().get_item_smelting_def(self.get_catalog_id());
    }
    pub fn get_un_ident_herb_def(&self, world: &World) -> ItemUnIdentHerbDef {
        return world.get_server().get_entity_handler().get_item_un_ident_herb_def(self.get_catalog_id());
    }
    pub fn is_edible(&self, world: &World) -> bool {
        return world.get_server().get_entity_handler().get_item_edible_heals(self.get_catalog_id()) > 0;
    }
    pub fn is_wieldable(&self, world: &World) -> bool {
        return self.get_def(world).is_wieldable();
    }
    pub fn wielding_affects_item(&self, world: &World, i: &Item) -> bool {
        if !i.is_wieldable(world) || !self.is_wieldable(world) {
            return false;
        }
        for affected in world.get_server().get_entity_handler().get_affected_types(self.get_def(world).get_wearable_id()).each() {
            if i.get_def(world).get_wearable_id() == affected {
                return true;
            }
        }
        return false;
    }
    pub fn set_attribute(&self, string: &Str, object: &Object) {
        self.f().attributes.get().put(string, object);
    }
}
