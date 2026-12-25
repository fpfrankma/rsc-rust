// Translated from com.openrsc.server.plugins.authentic.quests.members.digsite.DigsiteMiscs by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub DigsiteMiscs(DigsiteMiscsFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.digsite.DigsiteMiscs" [DropObjTrigger] {
    }
    methods {
        DROP_OBJ_TRIGGER_BLOCK_DROP_OBJ: fn(&Obj, &Player, Option<i32>, &Item, Option<bool>) -> bool = |this, player, inv_index, item, from_inventory| DigsiteMiscs::of(this).block_drop_obj(player, inv_index, item, from_inventory);
        DROP_OBJ_TRIGGER_ON_DROP_OBJ: for<'b> fn(&'b Obj, &'b Player, Option<i32>, &'b Item, Option<bool>) -> Later<'b, ()> = |this, player, inv_index, item, from_inventory| DigsiteMiscs::of(this).on_drop_obj(player, inv_index, item, from_inventory);
    }
}

impl DigsiteMiscs {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_drop_obj(&self, player: &Player, inv_index: Option<i32>, item: &Item, from_inventory: Option<bool>) -> bool {
        return DataConversions::in_array(&arr!([ItemId::UNIDENTIFIED_LIQUID.id(), ItemId::NITROGLYCERIN.id(), ItemId::MIXED_CHEMICALS_1.id(), ItemId::MIXED_CHEMICALS_2.id(), ItemId::EXPLOSIVE_COMPOUND.id()]), item.get_catalog_id());
    }
    pub fn on_drop_obj<'a>(&'a self, player: &'a Player, inv_index: Option<i32>, item: &'a Item, from_inventory: Option<bool>) -> Later<'a, ()> {
        Box::pin(async move {
            if item.get_catalog_id() == ItemId::UNIDENTIFIED_LIQUID.id() {
                player.message(&s("bang!"));
                player.get_carried_items().remove(&Item::new(ItemId::UNIDENTIFIED_LIQUID.id()));
                player.damage(((Functions::get_current_level(player, Skill::HITS().get().id().unwrap()) as f64) * 0.3 + 5.0) as i32);
                Functions::say_3(player, &null(), &arr!([s("Ow!")])).await;
                player.message(&s("The liquid exploded!"));
                player.message(&s("You were injured by the burning liquid"));
            } else if item.get_catalog_id() == ItemId::MIXED_CHEMICALS_1.id() || item.get_catalog_id() == ItemId::MIXED_CHEMICALS_2.id() {
                player.message(&s("bang!"));
                player.get_carried_items().remove(&Item::new(item.get_catalog_id()));
                player.damage(Functions::get_current_level(player, Skill::HITS().get().id().unwrap()) / 2 + 6);
                Functions::say_3(player, &null(), &arr!([s("Ow!")])).await;
                player.message(&s("The chemicals exploded!"));
                player.message(&s("You were injured by the exploding liquid"));
            } else if item.get_catalog_id() == ItemId::NITROGLYCERIN.id() {
                player.message(&s("bang!"));
                player.get_carried_items().remove(&Item::new(ItemId::NITROGLYCERIN.id()));
                player.damage(Functions::get_current_level(player, Skill::HITS().get().id().unwrap()) / 2 - 3);
                Functions::say_3(player, &null(), &arr!([s("Ow!")])).await;
                player.message(&s("The nitroglycerin exploded!"));
                player.message(&s("You were injured by the exploding liquid"));
            } else if item.get_catalog_id() == ItemId::EXPLOSIVE_COMPOUND.id() {
                Functions::mes(&arr!([s("bang!")]));
                Functions::delay_1(3).await;
                player.get_carried_items().remove(&Item::new(ItemId::EXPLOSIVE_COMPOUND.id()));
                player.damage(61);
                Functions::say_3(player, &null(), &arr!([s("Ow!")])).await;
                player.message(&s("The compound exploded!"));
                player.message(&s("You were badly injured by the exploding liquid"));
            }
        })
    }
}
