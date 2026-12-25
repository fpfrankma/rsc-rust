// Translated from com.openrsc.server.plugins.authentic.misc.DiskOfReturning by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub DiskOfReturning(DiskOfReturningFields): Obj, "com.openrsc.server.plugins.authentic.misc.DiskOfReturning" [OpInvTrigger] {
    }
    methods {
        OP_INV_TRIGGER_ON_OP_INV: for<'b> fn(&'b Obj, &'b Player, Option<i32>, &'b Item, &'b Str) -> Later<'b, ()> = |this, player, inv_index, item, command| DiskOfReturning::of(this).on_op_inv(player, inv_index, item, command);
        OP_INV_TRIGGER_BLOCK_OP_INV: fn(&Obj, &Player, Option<i32>, &Item, &Str) -> bool = |this, player, inv_index, item, command| DiskOfReturning::of(this).block_op_inv(player, inv_index, item, command);
    }
}

impl DiskOfReturning {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn inside_mines(&self, player: &Player) -> bool {
        return player.get_x() >= 250 && player.get_x() <= 315 && (player.get_y() >= 3325 && player.get_y() <= 3400);
    }
    pub fn on_op_inv<'a>(&'a self, player: &'a Player, inv_index: Option<i32>, item: &'a Item, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if item.get_catalog_id() == ItemId::DISK_OF_RETURNING.id() {
                if player.get_location().on_black_hole() {
                    player.message(&s("You spin your disk of returning"));
                    player.teleport_3(311, 3348, true);
                    player.get_carried_items().remove(&Item::new(ItemId::DISK_OF_RETURNING.id()));
                } else {
                    player.message(&s("The disk will only work from in Thordur's black hole"));
                }
            }
        })
    }
    pub fn block_op_inv(&self, player: &Player, inv_index: Option<i32>, item: &Item, command: &Str) -> bool {
        return item.get_catalog_id() == ItemId::DISK_OF_RETURNING.id();
    }
}
