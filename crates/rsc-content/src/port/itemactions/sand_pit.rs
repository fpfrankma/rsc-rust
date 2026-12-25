// Translated from com.openrsc.server.plugins.authentic.itemactions.SandPit by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub SandPit(SandPitFields): Obj, "com.openrsc.server.plugins.authentic.itemactions.SandPit" [UseLocTrigger] {
    }
    methods {
        USE_LOC_TRIGGER_BLOCK_USE_LOC: fn(&Obj, &Player, &GameObject, &Item) -> bool = |this, player, obj, item| SandPit::of(this).block_use_loc(player, obj, item);
        USE_LOC_TRIGGER_ON_USE_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Item) -> Later<'b, ()> = |this, player, obj, item| SandPit::of(this).on_use_loc(player, obj, item);
    }
}

impl SandPit {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_use_loc(&self, player: &Player, obj: &GameObject, item: &Item) -> bool {
        return obj.get_id() == 302 && item.get_catalog_id() == ItemId::BUCKET.id();
    }
    pub fn on_use_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if item.get_catalog_id() != ItemId::BUCKET.id() {
                player.message(&s("Nothing interesting happens"));
                return;
            }
            let mut repeat: i32 = 1;
            Functions::startbatch(repeat);
            self.batch_sand(player, item).await;
        })
    }
    pub fn batch_sand<'a>(&'a self, player: &'a Player, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            let mut item = item.clone();
            item = player.get_carried_items().get_inventory().get(player.get_carried_items().get_inventory().get_last_index_by_id_2(item.get_catalog_id(), &Optional::of(&Some(false))));
            Functions::thinkbubble(&item);
            player.message(&s("you fill the bucket with sand"));
            player.get_carried_items().remove(&item);
            player.get_carried_items().get_inventory().add(&Item::new(ItemId::SAND.id()));
            Functions::delay().await;
            Functions::updatebatch();
            if !Functions::ifinterrupted() && !Functions::isbatchcomplete() {
                self.batch_sand(player, &item).await;
            }
        })
    }
}
