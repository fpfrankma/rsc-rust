// Translated from com.openrsc.server.plugins.authentic.minigames.gnomerestaurant.GnomeSlice by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub GnomeSlice(GnomeSliceFields): Obj, "com.openrsc.server.plugins.authentic.minigames.gnomerestaurant.GnomeSlice" [UseInvTrigger] {
    }
    methods {
        USE_INV_TRIGGER_BLOCK_USE_INV: fn(&Obj, &Player, Option<i32>, &Item, &Item) -> bool = |this, player, inv_index, item1, item2| GnomeSlice::of(this).block_use_inv(player, inv_index, item1, item2);
        USE_INV_TRIGGER_ON_USE_INV: for<'b> fn(&'b Obj, &'b Player, Option<i32>, &'b Item, &'b Item) -> Later<'b, ()> = |this, player, inv_index, item1, item2| GnomeSlice::of(this).on_use_inv(player, inv_index, item1, item2);
    }
}

impl GnomeSlice {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_use_inv(&self, player: &Player, inv_index: Option<i32>, item1: &Item, item2: &Item) -> bool {
        if Functions::compare_items_ids(item1, item2, ItemId::KNIFE.id(), ItemId::ORANGE.id()) {
            return true;
        } else if Functions::compare_items_ids(item1, item2, ItemId::KNIFE.id(), ItemId::LIME.id()) {
            return true;
        } else if Functions::compare_items_ids(item1, item2, ItemId::KNIFE.id(), ItemId::PINEAPPLE.id()) || Functions::compare_items_ids(item1, item2, ItemId::KNIFE.id(), ItemId::FRESH_PINEAPPLE.id()) {
            return true;
        } else if Functions::compare_items_ids(item1, item2, ItemId::KNIFE.id(), ItemId::LEMON.id()) {
            return true;
        } else if Functions::compare_items_ids(item1, item2, ItemId::KNIFE.id(), ItemId::GRAPEFRUIT.id()) {
            return true;
        }
        return false;
    }
    pub fn on_use_inv<'a>(&'a self, player: &'a Player, inv_index: Option<i32>, item1: &'a Item, item2: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if Functions::compare_items_ids(item1, item2, ItemId::KNIFE.id(), ItemId::ORANGE.id()) {
                player.message(&s("you can slice or dice the orange"));
                let menu: i32 = Functions::multi(player, &arr!([s("slice orange"), s("dice orange")])).await;
                if menu == 0 {
                    player.message(&s("you slice the orange"));
                    player.get_carried_items().remove(&Item::new(ItemId::ORANGE.id()));
                    player.get_carried_items().get_inventory().add(&Item::new(ItemId::ORANGE_SLICES.id()));
                } else if menu == 1 {
                    player.message(&s("you cut the orange into chunks"));
                    player.get_carried_items().remove(&Item::new(ItemId::ORANGE.id()));
                    player.get_carried_items().get_inventory().add(&Item::new(ItemId::DICED_ORANGE.id()));
                }
            } else if Functions::compare_items_ids(item1, item2, ItemId::KNIFE.id(), ItemId::LIME.id()) {
                player.message(&s("you can slice or dice the lime"));
                let menu: i32 = Functions::multi(player, &arr!([s("slice lime"), s("dice lime")])).await;
                if menu == 0 {
                    player.message(&s("you slice the lime"));
                    player.get_carried_items().remove(&Item::new(ItemId::LIME.id()));
                    player.get_carried_items().get_inventory().add(&Item::new(ItemId::LIME_SLICES.id()));
                } else if menu == 1 {
                    player.message(&s("you cut the lime into chunks"));
                    player.get_carried_items().remove(&Item::new(ItemId::LIME.id()));
                    player.get_carried_items().get_inventory().add(&Item::new(ItemId::LIME_CHUNKS.id()));
                }
            } else if Functions::compare_items_ids(item1, item2, ItemId::KNIFE.id(), ItemId::PINEAPPLE.id()) || Functions::compare_items_ids(item1, item2, ItemId::KNIFE.id(), ItemId::FRESH_PINEAPPLE.id()) {
                let mut pineapple_id: i32 = 0;
                if Functions::compare_items_ids(item1, item2, ItemId::KNIFE.id(), ItemId::PINEAPPLE.id()) {
                    pineapple_id = ItemId::PINEAPPLE.id();
                } else {
                    pineapple_id = ItemId::FRESH_PINEAPPLE.id();
                }
                player.message(&s("you can slice or dice the pineapple"));
                let menu: i32 = Functions::multi(player, &arr!([s("slice pineapple"), s("dice pineapple")])).await;
                if menu == 0 {
                    player.message(&s("you slice the pineapple into rings"));
                    player.get_carried_items().remove(&Item::new(pineapple_id));
                    player.get_carried_items().get_inventory().add(&Item::new(ItemId::PINEAPPLE_RING.id()));
                    Functions::give(player, ItemId::PINEAPPLE_RING.id(), 3);
                } else if menu == 1 {
                    player.message(&s("you cut the pineapple into chunks"));
                    player.get_carried_items().remove(&Item::new(pineapple_id));
                    player.get_carried_items().get_inventory().add(&Item::new(ItemId::PINEAPPLE_CHUNKS.id()));
                }
            } else if Functions::compare_items_ids(item1, item2, ItemId::KNIFE.id(), ItemId::LEMON.id()) {
                player.message(&s("you can slice or dice the lemon"));
                let menu: i32 = Functions::multi(player, &arr!([s("slice lemon"), s("dice lemon")])).await;
                if menu == 0 {
                    player.message(&s("you slice the lemon"));
                    player.get_carried_items().remove(&Item::new(ItemId::LEMON.id()));
                    player.get_carried_items().get_inventory().add(&Item::new(ItemId::LEMON_SLICES.id()));
                } else if menu == 1 {
                    player.message(&s("you cut the lemon into chunks"));
                    player.get_carried_items().remove(&Item::new(ItemId::LEMON.id()));
                    player.get_carried_items().get_inventory().add(&Item::new(ItemId::DICED_LEMON.id()));
                }
            } else if Functions::compare_items_ids(item1, item2, ItemId::KNIFE.id(), ItemId::GRAPEFRUIT.id()) {
                player.message(&s("you can slice or dice the grapefruit"));
                let menu: i32 = Functions::multi(player, &arr!([s("slice grapefruit"), s("dice grapefruit")])).await;
                if menu == 0 {
                    player.message(&s("you slice the grapefruit"));
                    player.get_carried_items().remove(&Item::new(ItemId::GRAPEFRUIT.id()));
                    player.get_carried_items().get_inventory().add(&Item::new(ItemId::GRAPEFRUIT_SLICES.id()));
                } else if menu == 1 {
                    player.message(&s("you cut the grapefruit into chunks"));
                    player.get_carried_items().remove(&Item::new(ItemId::GRAPEFRUIT.id()));
                    player.get_carried_items().get_inventory().add(&Item::new(ItemId::DICED_GRAPEFRUIT.id()));
                }
            }
        })
    }
}
