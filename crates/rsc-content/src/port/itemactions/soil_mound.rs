// Translated from com.openrsc.server.plugins.authentic.itemactions.SoilMound by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub SoilMound(SoilMoundFields): Obj, "com.openrsc.server.plugins.authentic.itemactions.SoilMound" [UseLocTrigger] {
    }
    methods {
        USE_LOC_TRIGGER_BLOCK_USE_LOC: fn(&Obj, &Player, &GameObject, &Item) -> bool = |this, player, obj, item| SoilMound::of(this).block_use_loc(player, obj, item);
        USE_LOC_TRIGGER_ON_USE_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Item) -> Later<'b, ()> = |this, player, obj, item| SoilMound::of(this).on_use_loc(player, obj, item);
    }
}

impl SoilMound {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_use_loc(&self, player: &Player, obj: &GameObject, item: &Item) -> bool {
        return obj.get_id() == 1276 && item.get_catalog_id() == ItemId::BUCKET.id();
    }
    pub fn on_use_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            let item_id: i32 = item.get_catalog_id();
            let refilled_id: i32 = ItemId::SOIL.id();
            if item.get_noted() || item_id != ItemId::BUCKET.id() {
                player.message(&s("Nothing interesting happens"));
                return;
            }
            let mut repeat: i32 = 1;
            Functions::startbatch(repeat);
            self.batch_fill(player, item, refilled_id).await;
        })
    }
    pub fn batch_fill<'a>(&'a self, player: &'a Player, bucket: &'a Item, filled_id: i32) -> Later<'a, ()> {
        Box::pin(async move {
            let mut bucket = bucket.clone();
            bucket = player.get_carried_items().get_inventory().get(player.get_carried_items().get_inventory().get_last_index_by_id_2(bucket.get_catalog_id(), &Optional::of(&Some(false))));
            if bucket.is_null() {
                return;
            }
            Functions::thinkbubble(&bucket);
            player.message(&s("you fill the bucket with soil"));
            player.get_carried_items().remove(&bucket);
            Functions::give(player, filled_id, 1);
            Functions::delay().await;
            Functions::updatebatch();
            if !Functions::ifinterrupted() && !Functions::isbatchcomplete() {
                self.batch_fill(player, &bucket, filled_id).await;
            }
        })
    }
}
