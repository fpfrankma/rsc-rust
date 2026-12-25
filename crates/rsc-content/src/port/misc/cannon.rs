// Translated from com.openrsc.server.plugins.authentic.misc.Cannon by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Cannon(CannonFields): Obj, "com.openrsc.server.plugins.authentic.misc.Cannon" [OpLocTrigger, OpInvTrigger, UseLocTrigger] {
    }
    methods {
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| Cannon::of(this).block_op_loc(player, obj, command);
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, command| Cannon::of(this).on_op_loc(player, obj, command);
        OP_INV_TRIGGER_BLOCK_OP_INV: fn(&Obj, &Player, Option<i32>, &Item, &Str) -> bool = |this, player, inv_index, item, command| Cannon::of(this).block_op_inv(player, inv_index, item, command);
        OP_INV_TRIGGER_ON_OP_INV: for<'b> fn(&'b Obj, &'b Player, Option<i32>, &'b Item, &'b Str) -> Later<'b, ()> = |this, player, inv_index, item, command| Cannon::of(this).on_op_inv(player, inv_index, item, command);
        USE_LOC_TRIGGER_BLOCK_USE_LOC: fn(&Obj, &Player, &GameObject, &Item) -> bool = |this, player, obj, item| Cannon::of(this).block_use_loc(player, obj, item);
        USE_LOC_TRIGGER_ON_USE_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Item) -> Later<'b, ()> = |this, player, obj, item| Cannon::of(this).on_use_loc(player, obj, item);
    }
}

impl Cannon {
    #[allow(non_snake_case)]
    pub fn cannonObjectIDs() -> &'static Field<Array<i32>> {
        static_field!(Array<i32> = arr!([946, 947, 948, 943]))
    }
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn pickup_base(&self, player: &Player, object: &GameObject) {
        player.message(&s("you pick up the cannon"));
        player.message(&s("it's really heavy"));
        player.get_carried_items().get_inventory().add(&Item::new_int_int(ItemId::DWARF_CANNON_BASE.id(), 1));
        player.get_world().unregister_game_object(object);
        if player.get_cache().has_key(&s("has_cannon")) {
            player.get_cache().remove(&s("has_cannon"));
            player.get_cache().remove(&s("cannon_stage"));
            player.get_cache().remove(&s("cannon_x"));
            player.get_cache().remove(&s("cannon_y"));
        }
    }
    pub fn pickup_stand(&self, player: &Player, object: &GameObject) {
        player.message(&s("you pick up the cannon"));
        player.message(&s("it's really heavy"));
        player.get_carried_items().get_inventory().add(&Item::new_int_int(ItemId::DWARF_CANNON_BASE.id(), 1));
        player.get_carried_items().get_inventory().add(&Item::new_int_int(ItemId::DWARF_CANNON_STAND.id(), 1));
        player.get_world().unregister_game_object(object);
        if player.get_cache().has_key(&s("has_cannon")) {
            player.get_cache().remove(&s("has_cannon"));
            player.get_cache().remove(&s("cannon_stage"));
            player.get_cache().remove(&s("cannon_x"));
            player.get_cache().remove(&s("cannon_y"));
        }
    }
    pub fn pickup_barrels(&self, player: &Player, object: &GameObject) {
        player.message(&s("you pick up the cannon base"));
        player.message(&s("it's really heavy"));
        player.get_carried_items().get_inventory().add(&Item::new_int_int(ItemId::DWARF_CANNON_BASE.id(), 1));
        player.get_carried_items().get_inventory().add(&Item::new_int_int(ItemId::DWARF_CANNON_STAND.id(), 1));
        player.get_carried_items().get_inventory().add(&Item::new_int_int(ItemId::DWARF_CANNON_BARRELS.id(), 1));
        player.get_world().unregister_game_object(object);
        if player.get_cache().has_key(&s("has_cannon")) {
            player.get_cache().remove(&s("has_cannon"));
            player.get_cache().remove(&s("cannon_stage"));
            player.get_cache().remove(&s("cannon_x"));
            player.get_cache().remove(&s("cannon_y"));
        }
    }
    pub fn pickup_cannon(&self, player: &Player, object: &GameObject) {
        player.message(&s("you pick up the cannon"));
        player.message(&s("it's really heavy"));
        player.get_carried_items().get_inventory().add(&Item::new_int_int(ItemId::DWARF_CANNON_BASE.id(), 1));
        player.get_carried_items().get_inventory().add(&Item::new_int_int(ItemId::DWARF_CANNON_STAND.id(), 1));
        player.get_carried_items().get_inventory().add(&Item::new_int_int(ItemId::DWARF_CANNON_BARRELS.id(), 1));
        player.get_carried_items().get_inventory().add(&Item::new_int_int(ItemId::DWARF_CANNON_FURNACE.id(), 1));
        player.get_world().unregister_game_object(object);
        if player.get_cache().has_key(&s("has_cannon")) {
            player.get_cache().remove(&s("has_cannon"));
            player.get_cache().remove(&s("cannon_x"));
            player.get_cache().remove(&s("cannon_y"));
        }
    }
    pub fn handle_base<'a>(&'a self, player: &'a Player, item: &'a Item, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if command.equals_ignore_case(&s("set down")) {
                if player.get_quest_stage(ServerConstantsQuests::DWARF_CANNON) != -1 {
                    player.message(&s("you can't set up this cannon..."));
                    Functions::delay_1(3).await;
                    player.message(&s("...you need to complete the dwarf cannon quest"));
                    return;
                }
                if player.get_location().in_dwarf_area() {
                    player.message(&s("it is not permitted to set up a cannon..."));
                    Functions::delay_1(3).await;
                    player.message(&s("...this close to the dwarf black guard"));
                    return;
                }
                if player.get_cache().has_key(&s("has_cannon")) {
                    player.message(&s("you cannot construct more than one cannon at a time..."));
                    Functions::delay_1(3).await;
                    player.message(&s("if you have lost your cannon ..."));
                    Functions::delay_1(3).await;
                    player.message(&s("...go and see the dwarf cannon engineer"));
                    return;
                }
                if !player.get_view_area().get_game_object(&player.get_location()).is_null() {
                    player.message(&s("you can't set up the cannon here"));
                    return;
                }
                if player.get_location().in_bounds(562, 3314, 572, 3332) {
                    player.message(&s("you can't set up the cannon here"));
                    return;
                }
                player.reset_path();
                player.message(&s("you place the cannon base on the ground"));
                Functions::delay_1(3).await;
                if player.get_carried_items().remove(&Item::new(ItemId::DWARF_CANNON_BASE.id())) == -1 {
                    return;
                }
                let cannon_base: GameObject = GameObject::new_world_point_int_int_int_string(&player.get_world(), &player.get_location(), Cannon::cannonObjectIDs().get().at(0), 0, 0, &player.get_username());
                player.get_world().register_game_object(&cannon_base);
                player.get_cache().store(&s("has_cannon"), Some(true));
                player.get_cache().set(&s("cannon_x"), cannon_base.get_x());
                player.get_cache().set(&s("cannon_y"), cannon_base.get_y());
                player.get_cache().set(&s("cannon_stage"), 1);
            }
        })
    }
    pub fn add_cannon_stand(&self, player: &Player, item: &Item, object: &GameObject) {
        if item.get_catalog_id() == ItemId::DWARF_CANNON_STAND.id() && object.get_id() == 946 {
            if player.get_carried_items().remove(&Item::new(ItemId::DWARF_CANNON_STAND.id())) == -1 {
                return;
            }
            player.message(&s("you add the stand"));
            player.get_cache().set(&s("cannon_stage"), 2);
            player.get_world().unregister_game_object(object);
            let cannon_stand: GameObject = GameObject::new_world_point_int_int_int_string(&player.get_world(), &object.get_location(), Cannon::cannonObjectIDs().get().at(1), 0, 0, &player.get_username());
            player.get_world().register_game_object(&cannon_stand);
        } else {
            player.message(&s("these parts don't seem to fit together"));
        }
    }
    pub fn add_cannon_barrels(&self, player: &Player, item: &Item, object: &GameObject) {
        if item.get_catalog_id() == ItemId::DWARF_CANNON_BARRELS.id() && object.get_id() == 947 {
            if player.get_carried_items().remove(&Item::new(ItemId::DWARF_CANNON_BARRELS.id())) == -1 {
                return;
            }
            player.message(&s("you add the barrels"));
            player.get_world().unregister_game_object(object);
            let cannon_barrels: GameObject = GameObject::new_world_point_int_int_int_string(&player.get_world(), &object.get_location(), Cannon::cannonObjectIDs().get().at(2), 0, 0, &player.get_username());
            player.get_world().register_game_object(&cannon_barrels);
            player.get_cache().set(&s("cannon_stage"), 3);
        } else {
            player.message(&s("these parts don't seem to fit together"));
        }
    }
    pub fn add_cannon_furnace(&self, player: &Player, item: &Item, object: &GameObject) {
        if item.get_catalog_id() == ItemId::DWARF_CANNON_FURNACE.id() && object.get_id() == 948 {
            if player.get_carried_items().remove(&Item::new(ItemId::DWARF_CANNON_FURNACE.id())) == -1 {
                return;
            }
            player.message(&s("you add the furnace"));
            player.get_world().unregister_game_object(object);
            let cannon_furnace: GameObject = GameObject::new_world_point_int_int_int_string(&player.get_world(), &object.get_location(), Cannon::cannonObjectIDs().get().at(3), 0, 0, &player.get_username());
            player.get_world().register_game_object(&cannon_furnace);
            player.get_cache().set(&s("cannon_stage"), 4);
        } else {
            player.message(&s("these parts don't seem to fit together"));
        }
    }
    pub fn handle_fire(&self, player: &Player) {
        if !player.get_carried_items().get_inventory().contains(&Item::new(ItemId::MULTI_CANNON_BALL.id())) {
            player.message(&s("you're out of ammo"));
            return;
        } else if player.is_cannon_event_active() {
            return;
        }
        let cannon_event: FireCannonEvent = FireCannonEvent::new(&player.get_world(), player);
        player.set_cannon_event(&cannon_event);
        player.get_world().get_server().get_game_event_handler().add(&cannon_event);
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        if obj.get_id() == 943 && !command.equals_ignore_case(&s("fire")) {
            return true;
        } else if obj.get_id() == 943 && command.equals_ignore_case(&s("fire")) {
            return true;
        } else if obj.get_id() == 946 {
            return true;
        } else if obj.get_id() == 947 {
            return true;
        } else {
            return obj.get_id() == 948;
        }
        unreachable!()
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if Functions::in_array_object_objects(&obj.get_id().obj(), &arr!([Object::from(946_i32), Object::from(947_i32), Object::from(948_i32), Object::from(943_i32)])) && !obj.get_owner().equals(&player.get_username()) {
                if !command.equals_ignore_case(&s("fire")) {
                    player.message(&s("you can't pick that up, the owners still around"));
                } else {
                    player.message(&s("you can't fire this cannon..."));
                    Functions::delay_1(3).await;
                    player.message(&s("...it doesn't belong to you"));
                }
            } else if !command.equals_ignore_case(&s("fire")) && player.get_fatigue() >= 150000 {
                player.message(&s("you arms are too tired to pick it up"));
            } else if obj.get_id() == 946 {
                self.pickup_base(player, obj);
            } else if obj.get_id() == 947 {
                self.pickup_stand(player, obj);
            } else if obj.get_id() == 948 {
                self.pickup_barrels(player, obj);
            } else if obj.get_id() == 943 && !command.equals_ignore_case(&s("fire")) {
                self.pickup_cannon(player, obj);
            } else if obj.get_id() == 943 && command.equals_ignore_case(&s("fire")) {
                self.handle_fire(player);
            }
        })
    }
    pub fn block_op_inv(&self, player: &Player, inv_index: Option<i32>, item: &Item, command: &Str) -> bool {
        return item.get_catalog_id() == ItemId::DWARF_CANNON_BASE.id();
    }
    pub fn on_op_inv<'a>(&'a self, player: &'a Player, inv_index: Option<i32>, item: &'a Item, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if item.get_catalog_id() == ItemId::DWARF_CANNON_BASE.id() {
                self.handle_base(player, item, command).await;
            }
        })
    }
    pub fn block_use_loc(&self, player: &Player, obj: &GameObject, item: &Item) -> bool {
        if obj.get_id() == 946 {
            return true;
        }
        if obj.get_id() == 947 {
            return true;
        }
        if obj.get_id() == 948 {
            return true;
        }
        return obj.get_id() == 943 && item.get_catalog_id() == ItemId::MULTI_CANNON_BALL.id();
    }
    pub fn on_use_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == 946 {
                if !obj.get_owner().equals(&player.get_username()) {
                    player.message(&s("you can only add this stand to your own base"));
                    return;
                }
                self.add_cannon_stand(player, item, obj);
            }
            if obj.get_id() == 947 {
                if !obj.get_owner().equals(&player.get_username()) {
                    player.message(&s("you can only add the barrels to your own cannon"));
                    return;
                }
                self.add_cannon_barrels(player, item, obj);
            }
            if obj.get_id() == 948 {
                if !obj.get_owner().equals(&player.get_username()) {
                    player.message(&s("you can only add the furnace to your own cannon"));
                    return;
                }
                self.add_cannon_furnace(player, item, obj);
            }
            if obj.get_id() == 943 && item.get_catalog_id() == ItemId::MULTI_CANNON_BALL.id() {
                player.message(&s("the cannon loads automatically"));
            }
        })
    }
}
