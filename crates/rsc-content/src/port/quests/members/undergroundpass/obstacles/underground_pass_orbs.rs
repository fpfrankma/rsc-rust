// Translated from com.openrsc.server.plugins.authentic.quests.members.undergroundpass.obstacles.UndergroundPassOrbs by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub UndergroundPassOrbs(UndergroundPassOrbsFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.undergroundpass.obstacles.UndergroundPassOrbs" [OpLocTrigger, UseLocTrigger, TakeObjTrigger] {
    }
    methods {
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| UndergroundPassOrbs::of(this).block_op_loc(player, obj, command);
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, cmd| UndergroundPassOrbs::of(this).on_op_loc(player, obj, cmd);
        USE_LOC_TRIGGER_BLOCK_USE_LOC: fn(&Obj, &Player, &GameObject, &Item) -> bool = |this, player, obj, item| UndergroundPassOrbs::of(this).block_use_loc(player, obj, item);
        USE_LOC_TRIGGER_ON_USE_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Item) -> Later<'b, ()> = |this, player, obj, item| UndergroundPassOrbs::of(this).on_use_loc(player, obj, item);
        TAKE_OBJ_TRIGGER_ON_TAKE_OBJ: for<'b> fn(&'b Obj, &'b Player, &'b GroundItem) -> Later<'b, ()> = |this, player, i| UndergroundPassOrbs::of(this).on_take_obj(player, i);
        TAKE_OBJ_TRIGGER_BLOCK_TAKE_OBJ: fn(&Obj, &Player, &GroundItem) -> bool = |this, player, i| UndergroundPassOrbs::of(this).block_take_obj(player, i);
    }
}

impl UndergroundPassOrbs {
    #[allow(non_snake_case)]
    pub fn NORTH_PASSAGE() -> &'static Field<Array<i32>> {
        static_field!(Array<i32> = arr!([825, 828, 829]))
    }
    #[allow(non_snake_case)]
    pub fn SOUTH_WEST_PASSAGE() -> &'static Field<i32> {
        static_field!(i32 = 815)
    }
    #[allow(non_snake_case)]
    pub fn SOUTH_WEST_PASSAGE_CLIMB_UP() -> &'static Field<i32> {
        static_field!(i32 = 816)
    }
    #[allow(non_snake_case)]
    pub fn SOUTH_WEST_PASSAGE_CLIMB_UP_ROPE() -> &'static Field<i32> {
        static_field!(i32 = 817)
    }
    #[allow(non_snake_case)]
    pub fn SOUTH_WEST_STALAGMITE() -> &'static Field<i32> {
        static_field!(i32 = 818)
    }
    #[allow(non_snake_case)]
    pub fn WEST_PASSAGE() -> &'static Field<Array<i32>> {
        static_field!(Array<i32> = arr!([819, 820, 821, 822, 823, 824]))
    }
    #[allow(non_snake_case)]
    pub fn FURNACE() -> &'static Field<i32> {
        static_field!(i32 = 813)
    }
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        return Functions::in_array(obj.get_id(), &UndergroundPassOrbs::NORTH_PASSAGE().get()) || Functions::in_array(obj.get_id(), &UndergroundPassOrbs::WEST_PASSAGE().get()) || obj.get_id() == UndergroundPassOrbs::SOUTH_WEST_PASSAGE().get() || obj.get_id() == UndergroundPassOrbs::SOUTH_WEST_PASSAGE_CLIMB_UP().get() || obj.get_id() == UndergroundPassOrbs::SOUTH_WEST_PASSAGE_CLIMB_UP_ROPE().get() || obj.get_id() == UndergroundPassOrbs::SOUTH_WEST_STALAGMITE().get();
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, cmd: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if Functions::in_array(obj.get_id(), &UndergroundPassOrbs::NORTH_PASSAGE().get()) {
                if cmd.equals_ignore_case(&s("walk here")) {
                    Functions::mes(&arr!([s("you walk down the passage way")]));
                    Functions::delay_1(3).await;
                    player.message(&s("you step on a pressure trigger"));
                    player.message(&s("it's a trap"));
                    if obj.get_id() == 825 {
                        player.teleport(728, 3440);
                    } else if obj.get_id() == 828 {
                        player.teleport(728, 3438);
                    } else if obj.get_id() == 829 {
                        player.teleport(728, 3436);
                    }
                    obj.get_world().replace_game_object(obj, &GameObject::new_5(&obj.get_world(), &obj.get_location(), 826, obj.get_direction(), obj.get_type()));
                    obj.get_world().delayed_spawn_object(&obj.get_loc(), 640 * 8);
                    player.damage(Functions::get_current_level(player, Skill::HITS().get().id().unwrap()) / 5 + 5);
                    Functions::say_3(player, &null(), &arr!([s("aaarghh")])).await;
                } else {
                    Functions::mes(&arr!([s("you search the rocks")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("there seems to be some sort of spring activated trap")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("you may be able to wedge it open with something?")]));
                    Functions::delay_1(3).await;
                }
            } else if Functions::in_array(obj.get_id(), &UndergroundPassOrbs::WEST_PASSAGE().get()) {
                if cmd.equals_ignore_case(&s("clear")) {
                    player.message(&s("you move the rocks from your path"));
                    if obj.get_x() == player.get_x() - 1 {
                        player.teleport(player.get_x() - 2, 3446);
                    } else if obj.get_x() == player.get_x() - 2 {
                        player.teleport(player.get_x() - 3, 3446);
                    } else {
                        self.fall_back(player, obj).await;
                    }
                } else {
                    Functions::mes(&arr!([s("you search the rocks")]));
                    Functions::delay_1(3).await;
                    player.message(&s("you find a trip wire"));
                    let menu: i32 = Functions::multi(player, &arr!([s("step over trip wire"), s("back away")])).await;
                    if menu == 0 {
                        Functions::mes(&arr!([s("you carefully step over the trip wire")]));
                        Functions::delay_1(3).await;
                        if DataConversions::get_random().below(20) <= 2 {
                            player.message(&s("...but you brush against it"));
                            if obj.get_x() == player.get_x() - 1 {
                                player.teleport(player.get_x() - 2, 3446);
                                Functions::delay_1(2).await;
                            } else if obj.get_x() == player.get_x() - 2 {
                                player.teleport(player.get_x() - 3, 3446);
                                Functions::delay_1(2).await;
                            }
                            self.fall_back(player, obj).await;
                        } else {
                            if obj.get_x() == player.get_x() + 1 {
                                player.teleport(player.get_x() + 2, 3446);
                            } else if obj.get_x() == player.get_x() - 1 {
                                player.teleport(player.get_x() - 2, 3446);
                            } else if obj.get_x() == player.get_x() - 2 {
                                player.teleport(player.get_x() - 3, 3446);
                            }
                        }
                    }
                }
            } else if obj.get_id() == UndergroundPassOrbs::SOUTH_WEST_PASSAGE().get() {
                player.teleport(742, 3453);
                Functions::delay_1(2).await;
                Functions::mes(&arr!([s("you walk down the passage way")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("the floor seems unstable")]));
                Functions::delay_1(3).await;
                player.message(&s("suddenly with a huge creek the whole passage way swings down"));
                if player.get_cache().has_key(&s("stalagmite")) {
                    player.teleport(716, 3481);
                    player.message(&s("your rope saves you, slowly you lower yourself to the floor"));
                } else {
                    player.teleport(709, 3472);
                    player.message(&s("throwing you onto a pit of spikes"));
                    player.damage(Functions::get_current_level(player, Skill::HITS().get().id().unwrap()) / 5 + 5);
                    Functions::say_3(player, &null(), &arr!([s("aaarrrgh")])).await;
                }
            } else if obj.get_id() == UndergroundPassOrbs::SOUTH_WEST_PASSAGE_CLIMB_UP().get() {
                Functions::mes(&arr!([s("you begin to climb up the grill")]));
                Functions::delay_1(3).await;
                if DataConversions::get_random().below(10) <= 2 {
                    Functions::mes(&arr!([s("but you fall back to the floor")]));
                    Functions::delay_1(3).await;
                    player.message(&s("impailing yourself on the spike's once more"));
                    player.damage(Functions::get_current_level(player, Skill::HITS().get().id().unwrap()) / 5 + 5);
                    Functions::say_3(player, &null(), &arr!([s("aaarrrgh")])).await;
                } else {
                    player.teleport(737, 3453);
                    Functions::mes(&arr!([s("as you pull yourself up you hear a mechanical churning")]));
                    Functions::delay_1(3).await;
                    player.message(&s("as the passage raises back to it's original position"));
                }
            } else if obj.get_id() == UndergroundPassOrbs::SOUTH_WEST_PASSAGE_CLIMB_UP_ROPE().get() {
                player.message(&s("you pull your self up the rope"));
                Functions::mes(&arr!([s("and climb back into the cavern")]));
                Functions::delay().await;
                player.teleport(737, 3453);
                Functions::mes(&arr!([s("as you pull yourself up you hear a mechanical churning")]));
                Functions::delay_1(3).await;
                player.message(&s("as the passage raises back to it's original position"));
            } else if obj.get_id() == UndergroundPassOrbs::SOUTH_WEST_STALAGMITE().get() {
                Functions::mes(&arr!([s("you search the stalagmite")]));
                Functions::delay_1(3).await;
                if player.get_cache().has_key(&s("stalagmite")) {
                    player.message(&s("you untie your rope and place it in your satchel"));
                    Functions::give(player, ItemId::ROPE.id(), 1);
                    player.get_cache().remove(&s("stalagmite"));
                } else {
                    player.message(&s("but find nothing"));
                }
            }
        })
    }
    pub fn block_use_loc(&self, player: &Player, obj: &GameObject, item: &Item) -> bool {
        return item.get_catalog_id() == ItemId::PLANK.id() && (obj.get_id() == UndergroundPassOrbs::NORTH_PASSAGE().get().at(0) || obj.get_id() == UndergroundPassOrbs::NORTH_PASSAGE().get().at(2)) || item.get_catalog_id() == ItemId::ROPE.id() && obj.get_id() == UndergroundPassOrbs::SOUTH_WEST_STALAGMITE().get() || Functions::in_array_object_objects(&item.get_catalog_id().obj(), &arr!([ItemId::ORB_OF_LIGHT_WHITE.id().obj(), ItemId::ORB_OF_LIGHT_BLUE.id().obj(), ItemId::ORB_OF_LIGHT_PINK.id().obj(), ItemId::ORB_OF_LIGHT_YELLOW.id().obj()])) && obj.get_id() == UndergroundPassOrbs::FURNACE().get();
    }
    pub fn on_use_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if item.get_catalog_id() == ItemId::PLANK.id() && (obj.get_id() == UndergroundPassOrbs::NORTH_PASSAGE().get().at(0) || obj.get_id() == UndergroundPassOrbs::NORTH_PASSAGE().get().at(2)) {
                player.message(&s("you carefully place the planks over the pressure triggers"));
                player.message(&s("you walk across the wooden planks"));
                player.get_carried_items().remove(&Item::new(ItemId::PLANK.id()));
                let object: GameObject = GameObject::new_5(&player.get_world(), &Point::location(728, 3435), 827, 0, 0);
                object.get_world().register_game_object(&object);
                object.get_world().delayed_remove_object(&object, 640 * 5);
                player.teleport(728, 3438);
                Functions::delay_1(2).await;
                if obj.get_id() == UndergroundPassOrbs::NORTH_PASSAGE().get().at(0) {
                    player.teleport(728, 3435);
                } else if obj.get_id() == UndergroundPassOrbs::NORTH_PASSAGE().get().at(2) {
                    player.teleport(728, 3441);
                }
            } else if item.get_catalog_id() == ItemId::ROPE.id() && obj.get_id() == UndergroundPassOrbs::SOUTH_WEST_STALAGMITE().get() {
                Functions::mes(&arr!([s("you tie one end of the rope to the stalagmite")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("and the other around your waist")]));
                Functions::delay_1(3).await;
                player.get_carried_items().remove(&Item::new(ItemId::ROPE.id()));
                if !player.get_cache().has_key(&s("stalagmite")) {
                    player.get_cache().store(&s("stalagmite"), Some(true));
                }
            } else if Functions::in_array_object_objects(&item.get_catalog_id().obj(), &arr!([ItemId::ORB_OF_LIGHT_WHITE.id().obj(), ItemId::ORB_OF_LIGHT_BLUE.id().obj(), ItemId::ORB_OF_LIGHT_PINK.id().obj(), ItemId::ORB_OF_LIGHT_YELLOW.id().obj()])) && obj.get_id() == UndergroundPassOrbs::FURNACE().get() {
                player.message(&s("you throw the glowing orb into the furnace"));
                Functions::mes(&arr!([s("its light quickly dims and then dies")]));
                Functions::delay_1(3).await;
                player.message(&s("you feel a cold shudder run down your spine"));
                player.get_carried_items().remove(&Item::new(item.get_catalog_id()));
                if !Functions::at_quest_stages(player, ServerConstantsQuests::UNDERGROUND_PASS, &arr!([7, 8, -1])) {
                    if item.get_catalog_id() == ItemId::ORB_OF_LIGHT_WHITE.id() {
                        if !player.get_cache().has_key(&s("orb_of_light1")) {
                            player.get_cache().store(&s("orb_of_light1"), Some(true));
                        }
                    } else if item.get_catalog_id() == ItemId::ORB_OF_LIGHT_BLUE.id() {
                        if !player.get_cache().has_key(&s("orb_of_light2")) {
                            player.get_cache().store(&s("orb_of_light2"), Some(true));
                        }
                    } else if item.get_catalog_id() == ItemId::ORB_OF_LIGHT_PINK.id() {
                        if !player.get_cache().has_key(&s("orb_of_light3")) {
                            player.get_cache().store(&s("orb_of_light3"), Some(true));
                        }
                    } else if item.get_catalog_id() == ItemId::ORB_OF_LIGHT_YELLOW.id() {
                        if !player.get_cache().has_key(&s("orb_of_light4")) {
                            player.get_cache().store(&s("orb_of_light4"), Some(true));
                        }
                    }
                }
            }
        })
    }
    pub fn on_take_obj<'a>(&'a self, player: &'a Player, i: &'a GroundItem) -> Later<'a, ()> {
        Box::pin(async move {
            if i.get_id() == ItemId::ORB_OF_LIGHT_WHITE.id() {
                if player.get_carried_items().has_catalog_id_2(ItemId::ORB_OF_LIGHT_WHITE.id(), &Optional::<Option<bool>>::empty()) {
                    player.message(&s("you are already carrying this orb"));
                }
            } else if i.get_id() == ItemId::ORB_OF_LIGHT_BLUE.id() {
                if player.get_carried_items().has_catalog_id_2(ItemId::ORB_OF_LIGHT_BLUE.id(), &Optional::<Option<bool>>::empty()) {
                    player.message(&s("you are already carrying this orb"));
                }
            } else if i.get_id() == ItemId::ORB_OF_LIGHT_PINK.id() {
                if player.get_carried_items().has_catalog_id_2(ItemId::ORB_OF_LIGHT_PINK.id(), &Optional::<Option<bool>>::empty()) {
                    player.message(&s("you are already carrying this orb"));
                }
            } else if i.get_id() == ItemId::ORB_OF_LIGHT_YELLOW.id() {
                if player.get_carried_items().has_catalog_id_2(ItemId::ORB_OF_LIGHT_YELLOW.id(), &Optional::<Option<bool>>::empty()) {
                    player.message(&s("you are already carrying this orb"));
                }
            }
        })
    }
    pub fn block_take_obj(&self, player: &Player, i: &GroundItem) -> bool {
        if i.get_id() == ItemId::ORB_OF_LIGHT_WHITE.id() {
            if player.get_carried_items().has_catalog_id_2(ItemId::ORB_OF_LIGHT_WHITE.id(), &Optional::<Option<bool>>::empty()) {
                return true;
            }
            return false;
        } else if i.get_id() == ItemId::ORB_OF_LIGHT_BLUE.id() {
            if player.get_carried_items().has_catalog_id_2(ItemId::ORB_OF_LIGHT_BLUE.id(), &Optional::<Option<bool>>::empty()) {
                return true;
            }
            return false;
        } else if i.get_id() == ItemId::ORB_OF_LIGHT_PINK.id() {
            if player.get_carried_items().has_catalog_id_2(ItemId::ORB_OF_LIGHT_PINK.id(), &Optional::<Option<bool>>::empty()) {
                return true;
            }
            return false;
        } else if i.get_id() == ItemId::ORB_OF_LIGHT_YELLOW.id() {
            if player.get_carried_items().has_catalog_id_2(ItemId::ORB_OF_LIGHT_YELLOW.id(), &Optional::<Option<bool>>::empty()) {
                return true;
            }
            return false;
        }
        return false;
    }
    pub fn fall_back<'a>(&'a self, player: &'a Player, old: &'a GameObject) -> Later<'a, ()> {
        Box::pin(async move {
            if old.get_id() == UndergroundPassOrbs::WEST_PASSAGE().get().at(0) {
                Functions::delay().await;
                player.message(&s("you hear a strange mechanical sound"));
                player.teleport(735, 3446);
                self.damage_of_trap(player, old, &null(), -1).await;
                Functions::delay_1(3).await;
                player.message(&s("You've triggered a trap"));
            } else if old.get_id() == UndergroundPassOrbs::WEST_PASSAGE().get().at(1) {
                self.damage_of_trap(player, old, &null(), -1).await;
                player.teleport(735, 3446);
                self.first_fallback_trap(player, old).await;
            } else if old.get_id() == UndergroundPassOrbs::WEST_PASSAGE().get().at(2) {
                self.damage_of_trap(player, old, &null(), -1).await;
                player.teleport(738, 3446);
                Functions::delay_1(3).await;
                self.damage_of_trap(player, old, &GameObject::new_5(&player.get_world(), &Point::location(739, 3446), 773, 2, 0), 820).await;
                player.teleport(735, 3446);
                self.first_fallback_trap(player, old).await;
            } else if old.get_id() == UndergroundPassOrbs::WEST_PASSAGE().get().at(3) {
                self.damage_of_trap(player, old, &null(), -1).await;
                player.teleport(741, 3446);
                Functions::delay_1(3).await;
                self.damage_of_trap(player, old, &GameObject::new_5(&player.get_world(), &Point::location(742, 3446), 773, 2, 0), 821).await;
                player.teleport(738, 3446);
                Functions::delay_1(3).await;
                self.damage_of_trap(player, old, &GameObject::new_5(&player.get_world(), &Point::location(739, 3446), 773, 2, 0), 820).await;
                player.teleport(735, 3446);
                self.first_fallback_trap(player, old).await;
            } else if old.get_id() == UndergroundPassOrbs::WEST_PASSAGE().get().at(4) {
                self.damage_of_trap(player, old, &null(), -1).await;
                player.teleport(744, 3446);
                Functions::delay_1(3).await;
                self.damage_of_trap(player, old, &GameObject::new_5(&player.get_world(), &Point::location(745, 3446), 773, 2, 0), 822).await;
                player.teleport(741, 3446);
                Functions::delay_1(3).await;
                self.damage_of_trap(player, old, &GameObject::new_5(&player.get_world(), &Point::location(742, 3446), 773, 2, 0), 821).await;
                player.teleport(738, 3446);
                Functions::delay_1(3).await;
                self.damage_of_trap(player, old, &GameObject::new_5(&player.get_world(), &Point::location(739, 3446), 773, 2, 0), 820).await;
                player.teleport(735, 3446);
                self.first_fallback_trap(player, old).await;
            } else if old.get_id() == UndergroundPassOrbs::WEST_PASSAGE().get().at(5) {
                self.damage_of_trap(player, old, &null(), -1).await;
                player.teleport(747, 3446);
                Functions::delay_1(3).await;
                self.damage_of_trap(player, old, &GameObject::new_5(&player.get_world(), &Point::location(748, 3446), 773, 2, 0), 823).await;
                player.teleport(744, 3446);
                Functions::delay_1(3).await;
                self.damage_of_trap(player, old, &GameObject::new_5(&player.get_world(), &Point::location(745, 3446), 773, 2, 0), 822).await;
                player.teleport(741, 3446);
                Functions::delay_1(3).await;
                self.damage_of_trap(player, old, &GameObject::new_5(&player.get_world(), &Point::location(742, 3446), 773, 2, 0), 821).await;
                player.teleport(738, 3446);
                Functions::delay_1(3).await;
                self.damage_of_trap(player, old, &GameObject::new_5(&player.get_world(), &Point::location(739, 3446), 773, 2, 0), 820).await;
                player.teleport(735, 3446);
                self.first_fallback_trap(player, old).await;
            }
        })
    }
    pub fn first_fallback_trap<'a>(&'a self, player: &'a Player, old: &'a GameObject) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::delay_1(3).await;
            player.message(&s("you hear a strange mechanical sound"));
            self.damage_of_trap(player, old, &GameObject::new_5(&player.get_world(), &Point::location(736, 3446), 773, 2, 0), 819).await;
            Functions::delay_1(3).await;
            player.message(&s("You've triggered a trap"));
        })
    }
    pub fn damage_of_trap<'a>(&'a self, player: &'a Player, obj: &'a GameObject, _new: &'a GameObject, object_id: i32) -> Later<'a, ()> {
        Box::pin(async move {
            player.damage(Functions::get_current_level(player, Skill::HITS().get().id().unwrap()) / 16 + 2);
            if _new.is_null() {
                obj.get_world().replace_game_object(obj, &GameObject::new_5(&obj.get_world(), &obj.get_location(), 773, obj.get_direction(), obj.get_type()));
                obj.get_world().delayed_spawn_object(&obj.get_loc(), 3000);
                Functions::say_3(player, &null(), &arr!([s("aaarrghhh")])).await;
            } else {
                obj.get_world().register_game_object(_new);
                Functions::say_3(player, &null(), &arr!([s("aaarrghhh")])).await;
                obj.get_world().register_game_object(&GameObject::new_5(&player.get_world(), &Point::location(player.get_x() + 1, player.get_y()), object_id, 2, 0));
            }
        })
    }
}
