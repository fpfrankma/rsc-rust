// Translated from com.openrsc.server.plugins.authentic.minigames.gnomerestaurant.SwampToads by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub SwampToads(SwampToadsFields): Obj, "com.openrsc.server.plugins.authentic.minigames.gnomerestaurant.SwampToads" [TakeObjTrigger, OpInvTrigger] {
    }
    methods {
        OP_INV_TRIGGER_BLOCK_OP_INV: fn(&Obj, &Player, Option<i32>, &Item, &Str) -> bool = |this, player, inv_index, item, command| SwampToads::of(this).block_op_inv(player, inv_index, item, command);
        OP_INV_TRIGGER_ON_OP_INV: for<'b> fn(&'b Obj, &'b Player, Option<i32>, &'b Item, &'b Str) -> Later<'b, ()> = |this, player, inv_index, item, command| SwampToads::of(this).on_op_inv(player, inv_index, item, command);
        TAKE_OBJ_TRIGGER_BLOCK_TAKE_OBJ: fn(&Obj, &Player, &GroundItem) -> bool = |this, player, i| SwampToads::of(this).block_take_obj(player, i);
        TAKE_OBJ_TRIGGER_ON_TAKE_OBJ: for<'b> fn(&'b Obj, &'b Player, &'b GroundItem) -> Later<'b, ()> = |this, player, i| SwampToads::of(this).on_take_obj(player, i);
    }
}

impl SwampToads {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_op_inv(&self, player: &Player, inv_index: Option<i32>, item: &Item, command: &Str) -> bool {
        return item.get_catalog_id() == ItemId::SWAMP_TOAD.id();
    }
    pub fn on_op_inv<'a>(&'a self, player: &'a Player, inv_index: Option<i32>, item: &'a Item, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if item.get_catalog_id() == ItemId::SWAMP_TOAD.id() {
                Functions::mes(&arr!([s("you pull the legs off the toad")]));
                Functions::delay_1(3).await;
                player.message(&s("poor toad..at least they'll grow back"));
                player.get_carried_items().remove(&Item::new(item.get_catalog_id()));
                player.get_carried_items().get_inventory().add(&Item::new(ItemId::TOAD_LEGS.id()));
            }
        })
    }
    pub fn block_take_obj(&self, player: &Player, i: &GroundItem) -> bool {
        return i.get_id() == ItemId::SWAMP_TOAD.id();
    }
    pub fn on_take_obj<'a>(&'a self, player: &'a Player, i: &'a GroundItem) -> Later<'a, ()> {
        Box::pin(async move {
            if i.get_id() == ItemId::SWAMP_TOAD.id() {
                player.message(&s("you pick up the swamp toad"));
                if DataConversions::random(0, 10) >= 3 {
                    Functions::mes(&arr!([s("but it jumps out of your hands..")]));
                    Functions::delay_1(3).await;
                    player.message(&s("..slippery little blighters"));
                } else {
                    i.remove();
                    Functions::give(player, ItemId::SWAMP_TOAD.id(), 1);
                    player.message(&s("you just manage to hold onto it"));
                }
            }
        })
    }
}
