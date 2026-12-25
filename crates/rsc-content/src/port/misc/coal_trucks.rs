// Translated from com.openrsc.server.plugins.authentic.misc.CoalTrucks by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub CoalTrucks(CoalTrucksFields): Obj, "com.openrsc.server.plugins.authentic.misc.CoalTrucks" [OpLocTrigger, UseLocTrigger] {
    }
    methods {
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, command| CoalTrucks::of(this).on_op_loc(player, obj, command);
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| CoalTrucks::of(this).block_op_loc(player, obj, command);
        USE_LOC_TRIGGER_BLOCK_USE_LOC: fn(&Obj, &Player, &GameObject, &Item) -> bool = |this, player, obj, item| CoalTrucks::of(this).block_use_loc(player, obj, item);
        USE_LOC_TRIGGER_ON_USE_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Item) -> Later<'b, ()> = |this, player, obj, item| CoalTrucks::of(this).on_use_loc(player, obj, item);
    }
}

impl CoalTrucks {
    #[allow(non_snake_case)]
    pub fn COAL_TRUCK() -> &'static Field<i32> {
        static_field!(i32 = 383)
    }
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == CoalTrucks::COAL_TRUCK().get() {
                if player.get_cache().has_key(&s("coal_truck")) && player.get_cache().get_int(&s("coal_truck")) > 0 {
                    let coal_left: i32 = player.get_cache().get_int(&s("coal_truck"));
                    player.player_server_message(MessageType::QUEST, &s("You remove a piece of coal from the truck"));
                    Functions::give(player, ItemId::COAL.id(), 1);
                    player.get_cache().set(&s("coal_truck"), coal_left - 1);
                } else {
                    player.player_server_message(MessageType::QUEST, &s("there is no coal left in the truck\""));
                }
            }
        })
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        return obj.get_id() == CoalTrucks::COAL_TRUCK().get();
    }
    pub fn block_use_loc(&self, player: &Player, obj: &GameObject, item: &Item) -> bool {
        return obj.get_id() == CoalTrucks::COAL_TRUCK().get() && item.get_catalog_id() == ItemId::COAL.id();
    }
    pub fn on_use_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == CoalTrucks::COAL_TRUCK().get() && item.get_catalog_id() == ItemId::COAL.id() {
                let coal_amount: i32 = player.get_carried_items().get_inventory().count_id(ItemId::COAL.id());
                for i in 0..coal_amount {
                    if player.get_cache().has_key(&s("coal_truck")) {
                        if player.get_cache().get_int(&s("coal_truck")) >= 120 {
                            player.message(&s("The coal truck is full"));
                            break;
                        }
                        let coal_deposited: i32 = player.get_cache().get_int(&s("coal_truck"));
                        player.get_cache().set(&s("coal_truck"), coal_deposited + 1);
                    } else {
                        player.get_cache().set(&s("coal_truck"), 1);
                    }
                    player.player_server_message(MessageType::QUEST, &s("You put a piece of coal in the truck"));
                    player.get_carried_items().remove(&Item::new(ItemId::COAL.id()));
                    Functions::delay().await;
                }
            }
        })
    }
}
