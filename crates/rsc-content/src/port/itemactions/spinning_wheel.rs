// Translated from com.openrsc.server.plugins.authentic.itemactions.SpinningWheel by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub SpinningWheel(SpinningWheelFields): Obj, "com.openrsc.server.plugins.authentic.itemactions.SpinningWheel" [UseLocTrigger] {
    }
    methods {
        USE_LOC_TRIGGER_BLOCK_USE_LOC: fn(&Obj, &Player, &GameObject, &Item) -> bool = |this, player, obj, item| SpinningWheel::of(this).block_use_loc(player, obj, item);
        USE_LOC_TRIGGER_ON_USE_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Item) -> Later<'b, ()> = |this, player, obj, item| SpinningWheel::of(this).on_use_loc(player, obj, item);
    }
}

impl SpinningWheel {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_use_loc(&self, player: &Player, obj: &GameObject, item: &Item) -> bool {
        return obj.get_id() == 121;
    }
    pub fn on_use_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            let mut produce_id: i32 = -1;
            let mut required_level: i32 = -1;
            let mut experience: i32 = -1;
            let mut verb: Str = null();
            let mut consumed_item: Str = null();
            let mut produced_item: Str = null();
            if item.get_catalog_id() == ItemId::WOOL.id() {
                produce_id = ItemId::BALL_OF_WOOL.id();
                required_level = 1;
                experience = 10;
                verb = s("spin");
                consumed_item = s("sheeps wool");
                produced_item = s("nice ball of wool");
            } else if item.get_catalog_id() == ItemId::FLAX.id() {
                produce_id = ItemId::BOW_STRING.id();
                required_level = 10;
                experience = 60;
                verb = s("make");
                consumed_item = s("flax");
                produced_item = s("bow string");
            } else {
                player.message(&s("Nothing interesting happens"));
                return;
            }
            if produce_id == -1 {
                return;
            }
            let mut repeat: i32 = 1;
            let result_string: Str = cat!("You ", verb, " the ", consumed_item, " into a ", produced_item);
            Functions::startbatch(repeat);
            self.batch_spin(player, item, &result_string, produce_id, required_level, experience).await;
        })
    }
    pub fn batch_spin<'a>(&'a self, player: &'a Player, item: &'a Item, result_string: &'a Str, result_catalog_id: i32, required_level: i32, experience: i32) -> Later<'a, ()> {
        Box::pin(async move {
            let mut item = item.clone();
            if player.get_skills().get_level(Skill::CRAFTING().get().id().unwrap()) < required_level {
                Functions::mes(&arr!([cat!("You need to have a crafting of level ", required_level, " or higher to make a ", Item::new(result_catalog_id).get_def(&player.get_world()).get_name().to_lower_case())]));
                return;
            }
            item = player.get_carried_items().get_inventory().get(player.get_carried_items().get_inventory().get_last_index_by_id_2(item.get_catalog_id(), &Optional::of(&Some(false))));
            if item.is_null() {
                return;
            }
            player.get_carried_items().remove(&item);
            Functions::thinkbubble(&item);
            player.play_sound(&s("mechanical"));
            player.message(result_string);
            player.get_carried_items().get_inventory().add(&Item::new_int_int(result_catalog_id, 1));
            player.inc_exp(Skill::CRAFTING().get().id().unwrap(), experience, true);
            Functions::updatebatch();
            if !Functions::ifinterrupted() && !Functions::isbatchcomplete() {
                Functions::delay().await;
                self.batch_spin(player, &item, result_string, result_catalog_id, required_level, experience).await;
            }
        })
    }
}
