// Translated from com.openrsc.server.plugins.authentic.quests.members.undergroundpass.mechanism.UndergroundPassMechanismMap2 by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub UndergroundPassMechanismMap2(UndergroundPassMechanismMap2Fields): Obj, "com.openrsc.server.plugins.authentic.quests.members.undergroundpass.mechanism.UndergroundPassMechanismMap2" [UseLocTrigger] {
    }
    methods {
        USE_LOC_TRIGGER_BLOCK_USE_LOC: fn(&Obj, &Player, &GameObject, &Item) -> bool = |this, player, obj, item| UndergroundPassMechanismMap2::of(this).block_use_loc(player, obj, item);
        USE_LOC_TRIGGER_ON_USE_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Item) -> Later<'b, ()> = |this, player, obj, item| UndergroundPassMechanismMap2::of(this).on_use_loc(player, obj, item);
    }
}

impl UndergroundPassMechanismMap2 {
    #[allow(non_snake_case)]
    pub fn ITEMS_TO_FLAMES() -> &'static Field<Array<i32>> {
        static_field!(Array<i32> = arr!([ItemId::UNDERGROUND_PASS_UNICORN_HORN.id(), ItemId::COAT_OF_ARMS_RED.id(), ItemId::COAT_OF_ARMS_BLUE.id()]))
    }
    #[allow(non_snake_case)]
    pub fn BOULDER() -> &'static Field<i32> {
        static_field!(i32 = 867)
    }
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_use_loc(&self, player: &Player, obj: &GameObject, item: &Item) -> bool {
        return obj.get_id() == UndergroundPassObstaclesMap2::WALL_GRILL_EAST().get() && item.get_catalog_id() == ItemId::ROPE.id() || obj.get_id() == UndergroundPassObstaclesMap2::PASSAGE().get() && item.get_catalog_id() == ItemId::PLANK.id() || obj.get_id() == UndergroundPassMechanismMap2::BOULDER().get() && item.get_catalog_id() == ItemId::RAILING.id() || obj.get_id() == UndergroundPassObstaclesMap2::FLAMES_OF_ZAMORAK().get() && Functions::in_array(item.get_catalog_id(), &UndergroundPassMechanismMap2::ITEMS_TO_FLAMES().get()) || obj.get_id() == UndergroundPassObstaclesMap2::FLAMES_OF_ZAMORAK().get() && item.get_catalog_id() == ItemId::STAFF_OF_IBAN.id();
    }
    pub fn on_use_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == UndergroundPassObstaclesMap2::WALL_GRILL_EAST().get() && item.get_catalog_id() == ItemId::ROPE.id() {
                if player.get_x() == 763 && player.get_y() == 3463 {
                    player.message(&s("you can't reach the grill from here"));
                } else {
                    Functions::mes(&arr!([s("you tie the rope to the grill...")]));
                    Functions::delay_1(3).await;
                    player.message(&s("..and poke it through to the otherside"));
                    if !player.get_cache().has_key(&s("rope_wall_grill")) {
                        player.get_cache().store(&s("rope_wall_grill"), Some(true));
                    }
                }
            } else if item.get_catalog_id() == ItemId::PLANK.id() && obj.get_id() == UndergroundPassObstaclesMap2::PASSAGE().get() {
                player.message(&s("you carefully place the planks over the pressure triggers"));
                player.message(&s("you walk across the wooden planks"));
                player.get_carried_items().remove(&Item::new(ItemId::PLANK.id()));
                player.teleport(735, 3489);
                Functions::delay_1(2).await;
                if obj.get_x() == 737 {
                    player.teleport(732, 3489);
                } else if obj.get_x() == 733 {
                    player.teleport(738, 3489);
                }
            } else if obj.get_id() == UndergroundPassMechanismMap2::BOULDER().get() && item.get_catalog_id() == ItemId::RAILING.id() {
                Functions::mes(&arr!([s("you use the pole as leverage...")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("..and tip the bolder onto its side")]));
                Functions::delay_1(3).await;
                Functions::delloc(obj);
                Functions::addloc_3(&obj.get_world(), &obj.get_loc(), 5000);
                player.message(&s("it tumbles down the slope"));
                if player.get_quest_stage(ServerConstantsQuests::UNDERGROUND_PASS) == 3 {
                    player.update_quest_stage(ServerConstantsQuests::UNDERGROUND_PASS, 4);
                }
            } else if obj.get_id() == UndergroundPassObstaclesMap2::FLAMES_OF_ZAMORAK().get() && Functions::in_array(item.get_catalog_id(), &UndergroundPassMechanismMap2::ITEMS_TO_FLAMES().get()) {
                Functions::mes(&arr!([cat!("you throw the ", item.get_def(&player.get_world()).get_name().to_lower_case(), " into the flames")]));
                Functions::delay_1(3).await;
                if !Functions::at_quest_stages(player, ServerConstantsQuests::UNDERGROUND_PASS, &arr!([7, 8, -1])) {
                    if !player.get_cache().has_key(&s("flames_of_zamorak1")) && item.get_catalog_id() == ItemId::UNDERGROUND_PASS_UNICORN_HORN.id() {
                        player.get_cache().store(&s("flames_of_zamorak1"), Some(true));
                    }
                    if !player.get_cache().has_key(&s("flames_of_zamorak2")) && item.get_catalog_id() == ItemId::COAT_OF_ARMS_RED.id() {
                        player.get_cache().store(&s("flames_of_zamorak2"), Some(true));
                    }
                    let mut stage: i32 = 0;
                    if item.get_catalog_id() == ItemId::COAT_OF_ARMS_BLUE.id() {
                        if !player.get_cache().has_key(&s("flames_of_zamorak3")) {
                            player.get_cache().set(&s("flames_of_zamorak3"), 1);
                        } else {
                            stage = player.get_cache().get_int(&s("flames_of_zamorak3"));
                            if stage < 2 {
                                player.get_cache().set(&s("flames_of_zamorak3"), stage + 1);
                            }
                        }
                    }
                }
                player.get_carried_items().remove(&Item::new(item.get_catalog_id()));
                player.message(&s("you hear a howl in the distance"));
            } else if obj.get_id() == UndergroundPassObstaclesMap2::FLAMES_OF_ZAMORAK().get() && item.get_catalog_id() == ItemId::STAFF_OF_IBAN.id() {
                Functions::mes(&arr!([s("you hold the staff above the well")]));
                Functions::display_teleport_bubble(player, player.get_x(), player.get_y(), true);
                player.message(&s("and feel the power of zamorak flow through you"));
                player.get_cache().set(&s("Iban blast_casts"), 25);
            }
        })
    }
}
