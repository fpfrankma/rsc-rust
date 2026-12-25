// Translated from com.openrsc.server.content.DropTable by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub DropTable(DropTableFields): Obj, "com.openrsc.server.content.DropTable" [] {
        drops: List<DropTableDrop>,
        accessors: List<DropTableAccessor>,
        total_weight: i32,
        description: Str,
        drop_table_id: Str,
        rare: bool,
    }
    methods {
        TO_STRING: fn(&Obj) -> Str = |this| DropTable::of(this).to_string();
    }
}

impl DropTable {
    pub fn new(description: &Str) -> Self {
        let this = Self::create();
        this.init(description);
        this
    }
    pub fn init(&self, description: &Str) {
        self.init_3(description, &s(""), false);
    }
    pub fn new_2(description: &Str, rare: bool) -> Self {
        let this = Self::create();
        this.init_2(description, rare);
        this
    }
    pub fn init_2(&self, description: &Str, rare: bool) {
        self.init_3(description, &s(""), rare);
    }
    pub fn new_3(description: &Str, drop_table_id: &Str, rare: bool) -> Self {
        let this = Self::create();
        this.init_3(description, drop_table_id, rare);
        this
    }
    pub fn init_3(&self, description: &Str, drop_table_id: &Str, rare: bool) {
        self.f().drops.set(List::<DropTableDrop>::new());
        self.f().accessors.set(List::<DropTableAccessor>::new());
        self.f().total_weight.set(0);
        self.f().rare.set(rare);
        self.f().description.set(description.clone());
        self.f().drop_table_id.set(drop_table_id.clone());
    }
    pub fn to_string(&self) -> Str {
        return cat!("DropTable{drops=", self.f().drops.get(), ", totalWeight=", self.f().total_weight.get(), ", description='", self.f().description.get(), ch('\''), ch('}'));
    }
    pub fn clone_(&self) -> DropTable {
        return self.clone_1(&s(""));
    }
    pub fn clone_1(&self, description: &Str) -> DropTable {
        let cloned_drop_table: DropTable = DropTable::new_2(description, self.f().rare.get());
        for drop in self.f().drops.get().each() {
            if drop.f().type_.get() == DropTabledropType::NOTHING {
                cloned_drop_table.add_empty_drop(drop.f().weight.get());
            } else if drop.f().type_.get() == DropTabledropType::ITEM {
                cloned_drop_table.add_item_drop_4(drop.f().id.get(), drop.f().amount.get(), drop.f().weight.get(), drop.f().noted.get());
            } else if drop.f().type_.get() == DropTabledropType::TABLE {
                cloned_drop_table.add_table_drop(&drop.f().table.get(), drop.f().weight.get());
            }
        }
        return cloned_drop_table.clone();
    }
    pub fn get_total_weight(&self) -> i32 {
        return self.f().total_weight.get();
    }
    pub fn get_description(&self) -> Str {
        return self.f().description.get();
    }
    pub fn add_empty_drop(&self, weight: i32) {
        if weight < 0 {
            System::exit(0);
        }
        self.f().drops.get().add(&DropTableDrop::new_5(ItemId::NOTHING.id(), 0, weight, false, DropTabledropType::NOTHING));
        self.f().total_weight.add(weight);
    }
    pub fn add_item_drop(&self, item_id: i32, amount: i32, weight: i32) {
        self.add_item_drop_4(item_id, amount, weight, false);
    }
    pub fn add_item_drop_4(&self, item_id: i32, amount: i32, weight: i32, noted: bool) {
        self.f().drops.get().add(&DropTableDrop::new_5(item_id, amount, weight, noted, DropTabledropType::ITEM));
        self.f().total_weight.add(weight);
    }
    pub fn add_table_drop(&self, table: &DropTable, weight: i32) {
        self.f().drops.get().add(&DropTableDrop::new(table, weight));
        self.f().total_weight.add(weight);
    }
    pub fn roll_item(&self, ring_of_wealth: bool, owner: &Player) -> List<Item> {
        let roll_table: DropTable = self.clone();
        let hit: i32 = DataConversions::random(0, roll_table.f().total_weight.get() - 1);
        let mut sum: i32 = 0;
        let items: List<Item> = List::<Item>::new();
        for drop in roll_table.f().drops.get().each() {
            sum += drop.f().weight.get();
            let mut threshold: i32 = sum;
            if threshold > hit {
                if drop.f().type_.get() == DropTabledropType::NOTHING {
                    if ring_of_wealth {
                        items.add_all(&self.roll_item(false, owner));
                    }
                    break;
                } else if drop.f().type_.get() == DropTabledropType::ITEM {
                    if drop.f().weight.get() == 0 {
                        continue;
                    }
                    if owner.get_world().get_server().get_entity_handler().get_item_def(drop.f().id.get()).is_members_only() && !owner.get_world().get_server().get_config().f().member_world.get() {
                        continue;
                    }
                    if drop.f().id.get() == ItemId::UNHOLY_SYMBOL_MOULD.id() {
                        if owner.want_unholy_symbols() {
                            continue;
                        }
                    }
                    items.add(&Item::new_3(drop.f().id.get(), drop.f().amount.get(), drop.f().noted.get()));
                    break;
                } else if drop.f().type_.get() == DropTabledropType::TABLE {
                    let new_table: DropTable = drop.f().table.get().clone_();
                    let invariable_items_to_add: List<Item> = new_table.invariable_items(owner);
                    items.add_all(&invariable_items_to_add);
                    let only_tables: bool = invariable_items_to_add.is_empty() && new_table.get_total_weight() == 0;
                    if new_table.get_total_weight() > 0 {
                        let items_to_add: List<Item> = new_table.roll_item(false, owner);
                        if items_to_add.size() > 0 && ring_of_wealth && drop.f().table.get().f().rare.get() {
                            owner.player_server_message(MessageType::QUEST, &s("@ora@Your ring of wealth shines brightly!"));
                            owner.play_sound(&s("foundgem"));
                        }
                        items.add_all(&items_to_add);
                    } else if only_tables {
                        for table in new_table.f().drops.get().each() {
                            if table.f().type_.get() == DropTabledropType::TABLE {
                                items.add_all(&table.f().table.get().roll_item(ring_of_wealth, owner));
                            }
                        }
                    }
                    break;
                }
            }
        }
        return items.clone();
    }
    pub fn invariable_items(&self, owner: &Player) -> List<Item> {
        let mut total: i32 = 0;
        let items: List<Item> = List::<Item>::new();
        let it: Iter<DropTableDrop> = self.f().drops.get().iterator();
        while it.has_next() {
            let drop: DropTableDrop = it.next();
            total = total + drop.f().weight.get();
            if drop.f().weight.get() == 0 && drop.f().id.get() != ItemId::NOTHING.id() {
                let mut item: Item = null();
                item = Item::new_3(drop.f().id.get(), drop.f().amount.get(), drop.f().noted.get());
                it.remove_last();
                if DropTable::handle_ring_of_avarice(owner, &item) {
                    continue;
                }
                items.add(&item);
            }
        }
        return items.clone();
    }
    pub fn handle_ring_of_avarice(player: &Player, item: &Item) -> bool {
        let mut slot: i32 = -1;
        if player.get_carried_items().get_equipment().has_equipped(ItemId::RING_OF_AVARICE.id()) {
            let item_def: ItemDefinition = player.get_world().get_server().get_entity_handler().get_item_def(item.get_catalog_id());
            if !item_def.is_null() && item_def.is_stackable() {
                if player.get_carried_items().get_inventory().has_in_inventory(item.get_catalog_id()) {
                    player.get_carried_items().get_inventory().add(item);
                    return true;
                } else {
                    if player.get_carried_items().get_inventory().get_free_slots() > 0 {
                        player.get_carried_items().get_inventory().add(item);
                        return true;
                    } else {
                        player.message(&s("Your ring of Avarice tried to activate, but your inventory was full."));
                    }
                }
            }
        }
        return false;
    }
}

class! {
    pub DropTableDrop(DropTableDropFields): Obj, "com.openrsc.server.content.DropTable$Drop" [] {
        table: DropTable,
        type_: DropTabledropType,
        id: i32,
        amount: i32,
        weight: i32,
        noted: bool,
    }
    methods {
        TO_STRING: fn(&Obj) -> Str = |this| DropTableDrop::of(this).to_string();
    }
}

impl DropTableDrop {
    pub fn new_5(item_id: i32, amount: i32, weight: i32, noted: bool, type_: DropTabledropType) -> Self {
        let this = Self::create();
        this.init_5(item_id, amount, weight, noted, type_);
        this
    }
    pub fn init_5(&self, item_id: i32, amount: i32, weight: i32, noted: bool, type_: DropTabledropType) {
        self.f().table.set(null());
        self.f().id.set(-1);
        self.f().amount.set(0);
        self.f().id.set(item_id);
        self.f().amount.set(amount);
        self.f().weight.set(weight);
        self.f().noted.set(noted);
        self.f().type_.set(type_);
    }
    pub fn new(table: &DropTable, weight: i32) -> Self {
        let this = Self::create();
        this.init(table, weight);
        this
    }
    pub fn init(&self, table: &DropTable, weight: i32) {
        self.f().table.set(null());
        self.f().id.set(-1);
        self.f().amount.set(0);
        self.f().type_.set(DropTabledropType::TABLE);
        self.f().weight.set(weight);
        self.f().table.set(table.clone());
    }
    pub fn to_string(&self) -> Str {
        return cat!("Drop{table=", self.f().table.get(), ", type=", self.f().type_.get(), ", id=", self.f().id.get(), ", amount=", self.f().amount.get(), ", weight=", self.f().weight.get(), ", noted=", self.f().noted.get(), ch('}'));
    }
}

class! {
    pub DropTableAccessor(DropTableAccessorFields): Obj, "com.openrsc.server.content.DropTable$Accessor" [] {
    }
    methods {
    }
}

impl DropTableAccessor {
}

java_enum! {
    pub DropTabledropType(DropTabledropTypeFields) "com.openrsc.server.content.DropTable$dropType" [] {
    }
    constants {
        NOTHING = 0 => |it| it.init();
        ITEM = 1 => |it| it.init();
        TABLE = 2 => |it| it.init();
    }
}

impl DropTabledropType {
    pub fn init(&self) {
    }
}
