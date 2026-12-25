// Translated from com.openrsc.server.plugins.authentic.misc.Hopper by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Hopper(HopperFields): Obj, "com.openrsc.server.plugins.authentic.misc.Hopper" [UseLocTrigger, OpLocTrigger] {
    }
    methods {
        USE_LOC_TRIGGER_BLOCK_USE_LOC: fn(&Obj, &Player, &GameObject, &Item) -> bool = |this, player, obj, item| Hopper::of(this).block_use_loc(player, obj, item);
        USE_LOC_TRIGGER_ON_USE_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Item) -> Later<'b, ()> = |this, player, obj, item| Hopper::of(this).on_use_loc(player, obj, item);
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| Hopper::of(this).block_op_loc(player, obj, command);
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, command| Hopper::of(this).on_op_loc(player, obj, command);
    }
}

impl Hopper {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_use_loc(&self, player: &Player, obj: &GameObject, item: &Item) -> bool {
        return (obj.get_id() == 52 || obj.get_id() == 173 || obj.get_id() == 246 || obj.get_id() == 343) && item.get_catalog_id() == ItemId::GRAIN.id();
    }
    pub fn on_use_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if !obj.get_attribute_2(&s("contains_item"), &null::<Object>()).is_null() {
                player.message(&s("There is already grain in the hopper"));
                return;
            }
            Functions::thinkbubble(item);
            obj.set_attribute(&s("contains_item"), &item.get_catalog_id().obj());
            player.get_carried_items().remove(item);
            player.message(&s("You put the grain in the hopper"));
        })
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        return !obj.get_game_object_def().is_null() && obj.get_game_object_def().get_name().to_lower_case().equals(&s("hopper")) && command.equals(&s("operate"));
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::mes(&arr!([s("You operate the hopper")]));
            Functions::delay().await;
            player.play_sound(&s("mechanical"));
            let contains: i32 = obj.get_attribute_2(&s("contains_item"), &Some(-1)).unwrap();
            if contains != ItemId::GRAIN.id() {
                player.message(&s("Nothing interesting happens"));
                return;
            }
            player.message(&s("The grain slides down the chute"));
            let mut off_y: i32 = 0;
            if obj.get_x() == 179 && obj.get_y() == 2371 {
                off_y = -2;
            }
            if obj.get_id() == 246 {
                Functions::addobject_world_int_int_int_int(&player.get_world(), ItemId::FLOUR.id(), 1, 162, 3533);
            } else {
                Functions::addobject_world_int_int_int_int(&player.get_world(), ItemId::FLOUR.id(), 1, obj.get_x(), Formulae::get_new_y(Formulae::get_new_y(obj.get_y(), false), false) + off_y);
            }
            obj.remove_attribute(&s("contains_item"));
        })
    }
}
