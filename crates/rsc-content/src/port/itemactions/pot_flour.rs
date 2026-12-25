// Translated from com.openrsc.server.plugins.authentic.itemactions.PotFlour by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub PotFlour(PotFlourFields): Obj, "com.openrsc.server.plugins.authentic.itemactions.PotFlour" [UseObjTrigger, TakeObjTrigger] {
    }
    methods {
        USE_OBJ_TRIGGER_BLOCK_USE_OBJ: fn(&Obj, &Player, &GroundItem, &Item) -> bool = |this, player, item, my_item| PotFlour::of(this).block_use_obj(player, item, my_item);
        TAKE_OBJ_TRIGGER_BLOCK_TAKE_OBJ: fn(&Obj, &Player, &GroundItem) -> bool = |this, player, item| PotFlour::of(this).block_take_obj(player, item);
        USE_OBJ_TRIGGER_ON_USE_OBJ: for<'b> fn(&'b Obj, &'b Player, &'b GroundItem, &'b Item) -> Later<'b, ()> = |this, player, item, my_item| PotFlour::of(this).on_use_obj(player, item, my_item);
        TAKE_OBJ_TRIGGER_ON_TAKE_OBJ: for<'b> fn(&'b Obj, &'b Player, &'b GroundItem) -> Later<'b, ()> = |this, player, item| PotFlour::of(this).on_take_obj(player, item);
    }
}

impl PotFlour {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_use_obj(&self, player: &Player, item: &GroundItem, my_item: &Item) -> bool {
        return item.get_id() == ItemId::FLOUR.id() && my_item.get_catalog_id() == ItemId::POT.id();
    }
    pub fn block_take_obj(&self, player: &Player, item: &GroundItem) -> bool {
        return item.get_id() == ItemId::FLOUR.id();
    }
    pub fn on_use_obj<'a>(&'a self, player: &'a Player, item: &'a GroundItem, my_item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if my_item.get_catalog_id() == ItemId::POT.id() {
                if player.get_carried_items().remove(my_item) < 0 {
                    return;
                }
                self.take_flour(player, item);
                return;
            }
        })
    }
    pub fn on_take_obj<'a>(&'a self, player: &'a Player, item: &'a GroundItem) -> Later<'a, ()> {
        Box::pin(async move {
            if item.get_id() == ItemId::FLOUR.id() {
                if player.get_carried_items().has_catalog_id(ItemId::POT.id()) {
                    if player.get_carried_items().remove(&Item::new(ItemId::POT.id())) == -1 {
                        return;
                    }
                    self.take_flour(player, item);
                } else {
                    player.message(&s("I can't pick it up!"));
                    player.message(&s("I need a pot to hold it in"));
                }
            }
        })
    }
    pub fn take_flour(&self, player: &Player, item: &GroundItem) {
        if item.get_location().from_hopper() && EnchantedCrowns::should_activate(player, ItemId::CROWN_OF_DEW) {
            let dough_opt: i32 = if player.get_cache().has_key(&s("dough_conf")) { player.get_cache().get_int(&s("dough_conf")) } else { DataConversions::random(0, 3) };
            player.player_server_message(MessageType::QUEST, &s("Your crown shines and the flour humidifies"));
            player.player_server_message(MessageType::QUEST, &s("into some usable dough"));
            player.get_world().unregister_item(item);
            let mut dough_id: i32 = 0;
            match dough_opt {
                1 => {
                    dough_id = ItemId::PASTRY_DOUGH.id();
                }
                2 => {
                    dough_id = ItemId::PIZZA_BASE.id();
                }
                3 => {
                    dough_id = ItemId::UNCOOKED_PITTA_BREAD.id();
                }
                _ => {
                    dough_id = ItemId::BREAD_DOUGH.id();
                }
            }
            player.get_carried_items().get_inventory().add(&Item::new(dough_id));
            player.get_carried_items().get_inventory().add(&Item::new(ItemId::POT.id()));
            EnchantedCrowns::use_charge(player, ItemId::CROWN_OF_DEW);
        } else {
            player.message(&s("You put the flour in the pot"));
            player.get_world().unregister_item(item);
            player.get_carried_items().get_inventory().add(&Item::new(ItemId::POT_OF_FLOUR.id()));
        }
    }
}
