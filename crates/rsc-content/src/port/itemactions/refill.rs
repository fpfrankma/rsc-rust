// Translated from com.openrsc.server.plugins.authentic.itemactions.Refill by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Refill(RefillFields): Obj, "com.openrsc.server.plugins.authentic.itemactions.Refill" [UseLocTrigger] {
        valid_objects_well: Array<i32>,
        valid_objects_other: Array<i32>,
        refillable: Array<i32>,
        refilled: Array<i32>,
    }
    methods {
        USE_LOC_TRIGGER_BLOCK_USE_LOC: fn(&Obj, &Player, &GameObject, &Item) -> bool = |this, player, obj, item| Refill::of(this).block_use_loc(player, obj, item);
        USE_LOC_TRIGGER_ON_USE_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Item) -> Later<'b, ()> = |this, player, obj, item| Refill::of(this).on_use_loc(player, obj, item);
    }
}

impl Refill {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        self.f().valid_objects_well.set(arr!([2, 466, 814]));
        self.f().valid_objects_other.set(arr!([48, 26, 86, 1130]));
        self.f().refillable.set(arr!([ItemId::BUCKET.id(), ItemId::JUG.id(), ItemId::BOWL.id(), ItemId::EMPTY_VIAL.id(), ItemId::EMPTY_WATERING_CAN.id()]));
        self.f().refilled.set(arr!([ItemId::BUCKET_OF_WATER.id(), ItemId::JUG_OF_WATER.id(), ItemId::BOWL_OF_WATER.id(), ItemId::VIAL.id(), ItemId::WATERING_CAN.id()]));
    }
    pub fn block_use_loc(&self, player: &Player, obj: &GameObject, item: &Item) -> bool {
        return !item.get_noted() && (Functions::in_array(obj.get_id(), &self.f().valid_objects_other.get()) && Functions::in_array(item.get_catalog_id(), &self.f().refillable.get()) || Functions::in_array(obj.get_id(), &self.f().valid_objects_well.get()) && item.get_catalog_id() == ItemId::BUCKET.id());
    }
    pub fn on_use_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            {
                let mut i: i32 = 0;
                while i < self.f().refillable.get().len() {
                    if self.f().refillable.get().at(i) == item.get_catalog_id() {
                        let item_id: i32 = item.get_catalog_id();
                        let refilled_id: i32 = self.f().refilled.get().at(i);
                        let mut repeat: i32 = 1;
                        Functions::startbatch(repeat);
                        self.batch_refill(player, item, refilled_id, &self.get_fill_string(player, obj, item)).await;
                        break;
                    }
                    i += 1;
                }
            }
        })
    }
    pub fn get_fill_string(&self, player: &Player, obj: &GameObject, item: &Item) -> Str {
        return cat!("You fill the ", item.get_def(&player.get_world()).get_name().to_lower_case(), " from the ", obj.get_game_object_def().get_name().to_lower_case());
    }
    pub fn batch_refill<'a>(&'a self, player: &'a Player, item: &'a Item, refilled_id: i32, fill_string: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            let mut item = item.clone();
            item = player.get_carried_items().get_inventory().get(player.get_carried_items().get_inventory().get_last_index_by_id_2(item.get_catalog_id(), &Optional::of(&Some(false))));
            if item.is_null() {
                return;
            }
            Functions::thinkbubble(&item);
            player.play_sound(&s("filljug"));
            player.message(fill_string);
            player.get_carried_items().remove(&item);
            Functions::give(player, refilled_id, 1);
            Functions::delay().await;
            Functions::updatebatch();
            if !Functions::ifinterrupted() && !Functions::isbatchcomplete() {
                self.batch_refill(player, &item, refilled_id, fill_string).await;
            }
        })
    }
}
