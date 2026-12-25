// Translated from com.openrsc.server.plugins.authentic.minigames.fishingtrawler.BailingBucket by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub BailingBucket(BailingBucketFields): Obj, "com.openrsc.server.plugins.authentic.minigames.fishingtrawler.BailingBucket" [OpInvTrigger] {
    }
    methods {
        OP_INV_TRIGGER_ON_OP_INV: for<'b> fn(&'b Obj, &'b Player, Option<i32>, &'b Item, &'b Str) -> Later<'b, ()> = |this, player, inv_index, item, command| BailingBucket::of(this).on_op_inv(player, inv_index, item, command);
        OP_INV_TRIGGER_BLOCK_OP_INV: fn(&Obj, &Player, Option<i32>, &Item, &Str) -> bool = |this, player, inv_index, item, command| BailingBucket::of(this).block_op_inv(player, inv_index, item, command);
    }
}

impl BailingBucket {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn on_op_inv<'a>(&'a self, player: &'a Player, inv_index: Option<i32>, item: &'a Item, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            let trawler: FishingTrawler = player.get_world().get_fishing_trawler(player);
            if !trawler.is_null() && (trawler.get_ship_area_water().in_bounds(&player.get_location()) || trawler.get_ship_area().in_bounds(&player.get_location())) {
                if player.get_y() >= 741 && player.get_y() <= 743 {
                    player.message(&s("you bail a little water..."));
                } else {
                    player.message(&s("you begin to bail a bucket load of water"));
                }
                Functions::delay().await;
                trawler.bail_water();
            } else {
            }
        })
    }
    pub fn block_op_inv(&self, player: &Player, inv_index: Option<i32>, item: &Item, command: &Str) -> bool {
        return item.get_catalog_id() == ItemId::BAILING_BUCKET.id();
    }
}
