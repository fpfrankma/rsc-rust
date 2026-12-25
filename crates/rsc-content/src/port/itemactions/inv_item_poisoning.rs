// Translated from com.openrsc.server.plugins.authentic.itemactions.InvItemPoisoning by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub InvItemPoisoning(InvItemPoisoningFields): Obj, "com.openrsc.server.plugins.authentic.itemactions.InvItemPoisoning" [UseInvTrigger] {
    }
    methods {
        USE_INV_TRIGGER_BLOCK_USE_INV: fn(&Obj, &Player, Option<i32>, &Item, &Item) -> bool = |this, player, inv_index, item1, item2| InvItemPoisoning::of(this).block_use_inv(player, inv_index, item1, item2);
        USE_INV_TRIGGER_ON_USE_INV: for<'b> fn(&'b Obj, &'b Player, Option<i32>, &'b Item, &'b Item) -> Later<'b, ()> = |this, player, inv_index, item1, item2| InvItemPoisoning::of(this).on_use_inv(player, inv_index, item1, item2);
    }
}

impl InvItemPoisoning {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_use_inv(&self, player: &Player, inv_index: Option<i32>, item1: &Item, item2: &Item) -> bool {
        return item1.get_catalog_id() == ItemId::WEAPON_POISON.id() || item2.get_catalog_id() == ItemId::WEAPON_POISON.id();
    }
    pub fn on_use_inv<'a>(&'a self, player: &'a Player, inv_index: Option<i32>, item1: &'a Item, item2: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if item1.get_catalog_id() == ItemId::WEAPON_POISON.id() {
                self.apply_poison(player, item2);
            } else if item2.get_catalog_id() == ItemId::WEAPON_POISON.id() {
                self.apply_poison(player, item1);
            }
        })
    }
    pub fn apply_poison(&self, player: &Player, item: &Item) {
        let mut make_amount: i32 = 1;
        let mut max_amount: i32 = 0;
        let raw_item_name: Str = item.get_def(&player.get_world()).get_name().to_lower_case();
        let mut proc_item_name: Str = null();
        if item.get_def(&player.get_world()).is_stackable() {
            max_amount = if raw_item_name.contains(&s("dart")) { 6 } else { 5 };
            make_amount = if Functions::ifheld_3(player, item.get_catalog_id(), max_amount) { max_amount } else { player.get_carried_items().get_inventory().count_id(item.get_catalog_id()) };
            proc_item_name = s("some ");
            if raw_item_name.contains(&s("dart")) {
                proc_item_name = cat!(proc_item_name, "darts");
            } else if raw_item_name.contains(&s("bolt")) {
                proc_item_name = cat!(proc_item_name, "bolts");
            } else if raw_item_name.contains(&s("arrow")) {
                proc_item_name = cat!(proc_item_name, "arrows");
            } else {
                proc_item_name = cat!(proc_item_name, cat!(raw_item_name, if !raw_item_name.ends_with(&s("s")) { s("s") } else { s("") }));
            }
            proc_item_name = cat!(proc_item_name, "!");
        } else {
            proc_item_name = cat!("a ", raw_item_name, ".");
        }
        let poisoned_item: Item = self.get_poisoned_item(&player.get_world(), &item.get_def(&player.get_world()).get_name());
        if !poisoned_item.is_null() {
            if player.get_carried_items().remove(&Item::new(ItemId::WEAPON_POISON.id())) != -1 && player.get_carried_items().remove(&Item::new_int_int(item.get_catalog_id(), make_amount)) != -1 {
                player.message(&cat!("You poison ", proc_item_name));
                Functions::give(player, poisoned_item.get_catalog_id(), make_amount);
            }
        } else {
            player.message(&s("Nothing interesting happens"));
        }
    }
    pub fn get_poisoned_item(&self, world: &World, name: &Str) -> Item {
        let poisoned_version: Str = cat!("Poisoned ", name);
        let poisoned_version2: Str = cat!("Poison ", name);
        {
            let mut i: i32 = 0;
            while i < world.get_server().get_entity_handler().f().items.get().size() {
                let def: ItemDefinition = world.get_server().get_entity_handler().get_item_def(i);
                if def.get_name().equals_ignore_case(&poisoned_version) || def.get_name().equals_ignore_case(&poisoned_version2) {
                    return Item::new(i);
                }
                i += 1;
            }
        }
        return null();
    }
}
