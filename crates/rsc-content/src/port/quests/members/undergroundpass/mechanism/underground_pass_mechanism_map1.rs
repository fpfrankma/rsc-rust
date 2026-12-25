// Translated from com.openrsc.server.plugins.authentic.quests.members.undergroundpass.mechanism.UndergroundPassMechanismMap1 by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub UndergroundPassMechanismMap1(UndergroundPassMechanismMap1Fields): Obj, "com.openrsc.server.plugins.authentic.quests.members.undergroundpass.mechanism.UndergroundPassMechanismMap1" [UseInvTrigger, UseLocTrigger] {
    }
    methods {
        USE_INV_TRIGGER_BLOCK_USE_INV: fn(&Obj, &Player, Option<i32>, &Item, &Item) -> bool = |this, player, inv_index, item1, item2| UndergroundPassMechanismMap1::of(this).block_use_inv(player, inv_index, item1, item2);
        USE_INV_TRIGGER_ON_USE_INV: for<'b> fn(&'b Obj, &'b Player, Option<i32>, &'b Item, &'b Item) -> Later<'b, ()> = |this, player, inv_index, item1, item2| UndergroundPassMechanismMap1::of(this).on_use_inv(player, inv_index, item1, item2);
        USE_LOC_TRIGGER_BLOCK_USE_LOC: fn(&Obj, &Player, &GameObject, &Item) -> bool = |this, player, obj, item| UndergroundPassMechanismMap1::of(this).block_use_loc(player, obj, item);
        USE_LOC_TRIGGER_ON_USE_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Item) -> Later<'b, ()> = |this, player, obj, item| UndergroundPassMechanismMap1::of(this).on_use_loc(player, obj, item);
    }
}

impl UndergroundPassMechanismMap1 {
    #[allow(non_snake_case)]
    pub fn OLD_BRIDGE() -> &'static Field<i32> {
        static_field!(i32 = 726)
    }
    #[allow(non_snake_case)]
    pub fn STALACTITE_1() -> &'static Field<i32> {
        static_field!(i32 = 771)
    }
    #[allow(non_snake_case)]
    pub fn STALACTITE_2() -> &'static Field<i32> {
        static_field!(i32 = 798)
    }
    #[allow(non_snake_case)]
    pub fn SWAMP_CROSS() -> &'static Field<i32> {
        static_field!(i32 = 754)
    }
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_use_inv(&self, player: &Player, inv_index: Option<i32>, item1: &Item, item2: &Item) -> bool {
        let item_arrow1: Str = item1.get_def(&player.get_world()).get_name().to_lower_case();
        let item_arrow2: Str = item2.get_def(&player.get_world()).get_name().to_lower_case();
        return item1.get_catalog_id() == ItemId::DAMP_CLOTH.id() && item_arrow2.contains(&s("arrows")) || item_arrow1.contains(&s("arrows")) && item2.get_catalog_id() == ItemId::DAMP_CLOTH.id();
    }
    pub fn on_use_inv<'a>(&'a self, player: &'a Player, inv_index: Option<i32>, item1: &'a Item, item2: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            let item_arrow1: Str = item1.get_def(&player.get_world()).get_name().to_lower_case();
            let item_arrow2: Str = item2.get_def(&player.get_world()).get_name().to_lower_case();
            if item1.get_catalog_id() == ItemId::DAMP_CLOTH.id() && item_arrow2.contains(&s("arrows")) || item_arrow1.contains(&s("arrows")) && item2.get_catalog_id() == ItemId::DAMP_CLOTH.id() {
                let id_arrow: i32 = if item_arrow2.contains(&s("arrows")) { item2.get_catalog_id() } else { item1.get_catalog_id() };
                player.message(&s("you wrap the damp cloth around the arrow head"));
                player.get_carried_items().remove(&Item::new(ItemId::DAMP_CLOTH.id()));
                player.get_carried_items().remove(&Item::new(id_arrow));
                Functions::give(player, ItemId::ARROW.id(), 1);
            }
        })
    }
    pub fn block_use_loc(&self, player: &Player, obj: &GameObject, item: &Item) -> bool {
        return item.get_catalog_id() == ItemId::ARROW.id() && obj.get_id() == 97 || item.get_catalog_id() == ItemId::LIT_ARROW.id() && obj.get_id() == UndergroundPassMechanismMap1::OLD_BRIDGE().get() || item.get_catalog_id() == ItemId::ROPE.id() && (obj.get_id() == UndergroundPassMechanismMap1::STALACTITE_1().get() || obj.get_id() == UndergroundPassMechanismMap1::STALACTITE_2().get() || obj.get_id() == UndergroundPassMechanismMap1::STALACTITE_2().get() + 1) || item.get_catalog_id() == ItemId::ROCKS.id() && (obj.get_id() == UndergroundPassMechanismMap1::SWAMP_CROSS().get() || obj.get_id() == 795);
    }
    pub fn on_use_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if item.get_catalog_id() == ItemId::ARROW.id() && obj.get_id() == 97 {
                player.message(&s("you light the cloth wrapped arrow head"));
                player.get_carried_items().remove(&Item::new(ItemId::ARROW.id()));
                Functions::give(player, ItemId::LIT_ARROW.id(), 1);
            } else if item.get_catalog_id() == ItemId::LIT_ARROW.id() && obj.get_id() == UndergroundPassMechanismMap1::OLD_BRIDGE().get() {
                if self.has_a_bow(player) {
                    player.get_carried_items().remove(&Item::new(ItemId::LIT_ARROW.id()));
                    if Functions::get_current_level(player, Skill::RANGED().get().id().unwrap()) < 25 || player.get_y() != 3417 && player.get_x() < 701 {
                        Functions::mes(&arr!([s("you fire the lit arrow at the bridge")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("it burns out and has little effect")]));
                        Functions::delay_1(3).await;
                    } else {
                        Functions::mes(&arr!([s("you fire your arrow at the rope supporting the bridge")]));
                        Functions::delay_1(3).await;
                        if DataConversions::get_random().below(5) == 1 {
                            player.message(&s("the arrow just misses the rope"));
                        } else {
                            if player.get_quest_stage(ServerConstantsQuests::UNDERGROUND_PASS) == 2 {
                                player.update_quest_stage(ServerConstantsQuests::UNDERGROUND_PASS, 3);
                            }
                            Functions::mes(&arr!([s("the arrow impales the wooden bridge, just below the rope support")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("the rope catches alight and begins to burn")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("the bridge swings down creating a walkway")]));
                            Functions::delay_1(3).await;
                            player.get_world().replace_game_object(obj, &GameObject::new_5(&obj.get_world(), &obj.get_location(), 727, obj.get_direction(), obj.get_type()));
                            player.get_world().delayed_spawn_object(&obj.get_loc(), 10000);
                            player.teleport(702, 3420);
                            Functions::delay_1(2).await;
                            player.teleport(706, 3420);
                            Functions::delay().await;
                            player.teleport(709, 3420);
                            player.message(&s("you rush across the bridge"));
                        }
                    }
                } else {
                    player.message(&s("first you'll need a bow"));
                }
            } else if item.get_catalog_id() == ItemId::ROPE.id() && (obj.get_id() == UndergroundPassMechanismMap1::STALACTITE_1().get() || obj.get_id() == UndergroundPassMechanismMap1::STALACTITE_2().get() || obj.get_id() == UndergroundPassMechanismMap1::STALACTITE_2().get() + 1) {
                Functions::mes(&arr!([s("you lasso the rope around the stalactite")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("and pull yourself up")]));
                Functions::delay_1(3).await;
                if obj.get_id() == UndergroundPassMechanismMap1::STALACTITE_1().get() {
                    player.teleport(695, 3435);
                } else if obj.get_id() == UndergroundPassMechanismMap1::STALACTITE_2().get() {
                    player.teleport(677, 3435);
                } else if obj.get_id() == UndergroundPassMechanismMap1::STALACTITE_2().get() + 1 {
                    player.teleport(682, 3436);
                }
                player.message(&s("you climb from stalactite to stalactite and over the rocks"));
            } else if item.get_catalog_id() == ItemId::ROCKS.id() && obj.get_id() == UndergroundPassMechanismMap1::SWAMP_CROSS().get() {
                Functions::mes(&arr!([s("you throw the rocks onto the swamp")]));
                Functions::delay_1(3).await;
                player.message(&s("and carefully tread from one to another"));
                player.get_carried_items().remove(&Item::new(ItemId::ROCKS.id()));
                let object: GameObject = GameObject::new_5(&player.get_world(), &Point::location(697, 3441), 774, 2, 0);
                player.get_world().register_game_object(&object);
                player.get_world().delayed_remove_object(&object, 10000);
                if player.get_x() <= 695 {
                    player.teleport(698, 3441);
                    Functions::delay_1(2).await;
                    player.teleport(700, 3441);
                } else {
                    player.teleport(698, 3441);
                    Functions::delay_1(2).await;
                    player.teleport(695, 3441);
                }
            } else if item.get_catalog_id() == ItemId::ROCKS.id() && obj.get_id() == 795 {
                Functions::mes(&arr!([s("you throw the rocks onto the swamp")]));
                Functions::delay_1(3).await;
                player.message(&s("and carefully tread from one to another"));
                player.get_carried_items().remove(&Item::new(ItemId::ROCKS.id()));
                let object: GameObject = GameObject::new_5(&player.get_world(), &Point::location(714, 3418), 774, 0, 0);
                player.get_world().register_game_object(&object);
                player.get_world().delayed_remove_object(&object, 10000);
                if player.get_y() >= 3418 {
                    player.teleport(715, 3416);
                } else {
                    player.teleport(713, 3420);
                }
            }
        })
    }
    pub fn has_a_bow(&self, player: &Player) -> bool {
        {
            for bow in player.get_carried_items().get_inventory().get_items().each() {
                let bow_name: Str = bow.get_def(&player.get_world()).get_name().to_lower_case();
                if bow_name.contains(&s("bow")) {
                    return true;
                }
            }
            return false;
        }
        unreachable!()
    }
}
