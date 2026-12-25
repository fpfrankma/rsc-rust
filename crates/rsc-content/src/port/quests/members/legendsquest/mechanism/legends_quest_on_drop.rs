// Translated from com.openrsc.server.plugins.authentic.quests.members.legendsquest.mechanism.LegendsQuestOnDrop by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub LegendsQuestOnDrop(LegendsQuestOnDropFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.legendsquest.mechanism.LegendsQuestOnDrop" [DropObjTrigger] {
    }
    methods {
        DROP_OBJ_TRIGGER_BLOCK_DROP_OBJ: fn(&Obj, &Player, Option<i32>, &Item, Option<bool>) -> bool = |this, player, inv_index, item, from_inventory| LegendsQuestOnDrop::of(this).block_drop_obj(player, inv_index, item, from_inventory);
        DROP_OBJ_TRIGGER_ON_DROP_OBJ: for<'b> fn(&'b Obj, &'b Player, Option<i32>, &'b Item, Option<bool>) -> Later<'b, ()> = |this, player, inv_index, item, from_inventory| LegendsQuestOnDrop::of(this).on_drop_obj(player, inv_index, item, from_inventory);
    }
}

impl LegendsQuestOnDrop {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_drop_obj(&self, player: &Player, inv_index: Option<i32>, item: &Item, from_inventory: Option<bool>) -> bool {
        return Functions::in_array_object_objects(&item.get_catalog_id().obj(), &arr!([ItemId::A_CHUNK_OF_CRYSTAL.id().obj(), ItemId::A_LUMP_OF_CRYSTAL.id().obj(), ItemId::A_HUNK_OF_CRYSTAL.id().obj(), ItemId::A_RED_CRYSTAL.id().obj(), ItemId::A_GLOWING_RED_CRYSTAL.id().obj(), ItemId::BLESSED_GOLDEN_BOWL_WITH_PURE_WATER.id().obj(), ItemId::BLESSED_GOLDEN_BOWL_WITH_PLAIN_WATER.id().obj(), ItemId::GOLDEN_BOWL_WITH_PURE_WATER.id().obj(), ItemId::GOLDEN_BOWL_WITH_PLAIN_WATER.id().obj()]));
    }
    pub fn on_drop_obj<'a>(&'a self, player: &'a Player, inv_index: Option<i32>, item: &'a Item, from_inventory: Option<bool>) -> Later<'a, ()> {
        Box::pin(async move {
            if item.get_catalog_id() == ItemId::BLESSED_GOLDEN_BOWL_WITH_PURE_WATER.id() || item.get_catalog_id() == ItemId::BLESSED_GOLDEN_BOWL_WITH_PLAIN_WATER.id() {
                player.get_carried_items().remove(&Item::new(item.get_catalog_id()));
                player.message(&s("You drop the bowl on the floor and the water spills out everywhere."));
                Functions::addobject_world_int_int_int_int(&player.get_world(), ItemId::BLESSED_GOLDEN_BOWL.id(), 1, player.get_x(), player.get_y());
            } else if item.get_catalog_id() == ItemId::GOLDEN_BOWL_WITH_PURE_WATER.id() || item.get_catalog_id() == ItemId::GOLDEN_BOWL_WITH_PLAIN_WATER.id() {
                player.get_carried_items().remove(&Item::new(item.get_catalog_id()));
                player.message(&s("You drop the bowl on the floor and the water spills out everywhere."));
                Functions::addobject_world_int_int_int_int(&player.get_world(), ItemId::GOLDEN_BOWL.id(), 1, player.get_x(), player.get_y());
            } else if Functions::in_array_object_objects(&item.get_catalog_id().obj(), &arr!([ItemId::A_CHUNK_OF_CRYSTAL.id().obj(), ItemId::A_LUMP_OF_CRYSTAL.id().obj(), ItemId::A_HUNK_OF_CRYSTAL.id().obj(), ItemId::A_RED_CRYSTAL.id().obj(), ItemId::A_GLOWING_RED_CRYSTAL.id().obj()])) {
                player.get_carried_items().remove(&Item::new(item.get_catalog_id()));
            }
        })
    }
}
