// Translated from com.openrsc.server.plugins.authentic.quests.members.undergroundpass.obstacles.UndergroundPassDungeonFloor by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub UndergroundPassDungeonFloor(UndergroundPassDungeonFloorFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.undergroundpass.obstacles.UndergroundPassDungeonFloor" [OpLocTrigger, OpBoundTrigger, UseLocTrigger] {
    }
    methods {
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| UndergroundPassDungeonFloor::of(this).block_op_loc(player, obj, command);
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, command| UndergroundPassDungeonFloor::of(this).on_op_loc(player, obj, command);
        USE_LOC_TRIGGER_BLOCK_USE_LOC: fn(&Obj, &Player, &GameObject, &Item) -> bool = |this, player, obj, item| UndergroundPassDungeonFloor::of(this).block_use_loc(player, obj, item);
        USE_LOC_TRIGGER_ON_USE_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Item) -> Later<'b, ()> = |this, player, obj, item| UndergroundPassDungeonFloor::of(this).on_use_loc(player, obj, item);
        OP_BOUND_TRIGGER_BLOCK_OP_BOUND: fn(&Obj, &Player, &GameObject, Option<i32>) -> bool = |this, player, obj, click| UndergroundPassDungeonFloor::of(this).block_op_bound(player, obj, click);
        OP_BOUND_TRIGGER_ON_OP_BOUND: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, Option<i32>) -> Later<'b, ()> = |this, player, obj, click| UndergroundPassDungeonFloor::of(this).on_op_bound(player, obj, click);
    }
}

impl UndergroundPassDungeonFloor {
    #[allow(non_snake_case)]
    pub fn SPIDER_NEST_RAILING() -> &'static Field<i32> {
        static_field!(i32 = 171)
    }
    #[allow(non_snake_case)]
    pub fn LADDER() -> &'static Field<i32> {
        static_field!(i32 = 920)
    }
    #[allow(non_snake_case)]
    pub fn TOMB_OF_IBAN() -> &'static Field<i32> {
        static_field!(i32 = 878)
    }
    #[allow(non_snake_case)]
    pub fn DWARF_BARREL() -> &'static Field<i32> {
        static_field!(i32 = 880)
    }
    #[allow(non_snake_case)]
    pub fn PILE_OF_MUD() -> &'static Field<i32> {
        static_field!(i32 = 890)
    }
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        return obj.get_id() == UndergroundPassDungeonFloor::LADDER().get() || obj.get_id() == UndergroundPassDungeonFloor::TOMB_OF_IBAN().get() || obj.get_id() == UndergroundPassDungeonFloor::DWARF_BARREL().get() || obj.get_id() == UndergroundPassDungeonFloor::PILE_OF_MUD().get();
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == UndergroundPassDungeonFloor::LADDER().get() {
                Functions::mes(&arr!([s("you climb the ladder")]));
                Functions::delay_1(3).await;
                player.message(&s("it leads to some stairs, you walk up..."));
                player.teleport(782, 3549);
            } else if obj.get_id() == UndergroundPassDungeonFloor::TOMB_OF_IBAN().get() {
                Functions::mes(&arr!([s("you try to open the door of the tomb")]));
                Functions::delay_1(3).await;
                player.message(&s("but the door refuses to open"));
                Functions::mes(&arr!([s("you hear a noise from below")]));
                Functions::delay_1(3).await;
                player.message(&s("@red@leave me be"));
                let claws_of_iban: GameObject = GameObject::new_5(&player.get_world(), &Point::location(player.get_x(), player.get_y()), 879, 0, 0);
                Functions::addloc(&claws_of_iban);
                player.damage(Functions::get_current_level(player, Skill::HITS().get().id().unwrap()) / 5 + 5);
                Functions::say_3(player, &null(), &arr!([s("aaarrgghhh")])).await;
                Functions::delay_1(2).await;
                Functions::delloc(&claws_of_iban);
            } else if obj.get_id() == UndergroundPassDungeonFloor::DWARF_BARREL().get() {
                if !player.get_carried_items().has_catalog_id_2(ItemId::BUCKET.id(), &Optional::of(&Some(false))) {
                    player.message(&s("you need a bucket first"));
                } else {
                    player.message(&s("you poor some of the strong brew into your bucket"));
                    player.get_carried_items().remove(&Item::new(ItemId::BUCKET.id()));
                    player.get_carried_items().get_inventory().add(&Item::new(ItemId::DWARF_BREW.id()));
                }
            } else if obj.get_id() == UndergroundPassDungeonFloor::PILE_OF_MUD().get() {
                Functions::mes(&arr!([s("you climb the pile of mud")]));
                Functions::delay_1(3).await;
                player.message(&s("it leads to an old stair way"));
                player.teleport(773, 3417);
            }
        })
    }
    pub fn block_use_loc(&self, player: &Player, obj: &GameObject, item: &Item) -> bool {
        return obj.get_id() == UndergroundPassDungeonFloor::TOMB_OF_IBAN().get() && (item.get_catalog_id() == ItemId::DWARF_BREW.id() || item.get_catalog_id() == ItemId::TINDERBOX.id());
    }
    pub fn on_use_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == UndergroundPassDungeonFloor::TOMB_OF_IBAN().get() && item.get_catalog_id() == ItemId::DWARF_BREW.id() {
                if player.get_cache().has_key(&s("doll_of_iban")) && player.get_quest_stage(ServerConstantsQuests::UNDERGROUND_PASS) == 6 {
                    player.message(&s("you pour the strong alcohol over the tomb"));
                    if !player.get_cache().has_key(&s("brew_on_tomb")) && !player.get_cache().has_key(&s("ash_on_doll")) {
                        player.get_cache().store(&s("brew_on_tomb"), Some(true));
                    }
                    player.get_carried_items().remove(&Item::new(ItemId::DWARF_BREW.id()));
                    player.get_carried_items().get_inventory().add(&Item::new(ItemId::BUCKET.id()));
                } else {
                    Functions::mes(&arr!([s("you consider pouring the brew over the grave")]));
                    Functions::delay_1(3).await;
                    player.message(&s("but it seems such a waste"));
                }
            } else if obj.get_id() == UndergroundPassDungeonFloor::TOMB_OF_IBAN().get() && item.get_catalog_id() == ItemId::TINDERBOX.id() {
                Functions::mes(&arr!([s("you try to set alight to the tomb")]));
                Functions::delay_1(3).await;
                if player.get_cache().has_key(&s("brew_on_tomb")) && !player.get_cache().has_key(&s("ash_on_doll")) {
                    Functions::mes(&arr!([s("it bursts into flames")]));
                    Functions::delay_1(3).await;
                    Functions::changeloc(obj, &GameObject::new_5(&obj.get_world(), &obj.get_location(), 97, obj.get_direction(), obj.get_type()));
                    Functions::addloc_3(&obj.get_world(), &obj.get_loc(), 10000);
                    Functions::mes(&arr!([s("you search through the remains")]));
                    Functions::delay_1(3).await;
                    if !player.get_carried_items().has_catalog_id_2(ItemId::IBANS_ASHES.id(), &Optional::of(&Some(false))) {
                        player.message(&s("and find the ashes of ibans corpse"));
                        Functions::addobject(ItemId::IBANS_ASHES.id(), 1, 726, 654, player);
                    } else {
                        player.message(&s("but find nothing"));
                    }
                    player.get_cache().remove(&s("brew_on_tomb"));
                } else {
                    player.message(&s("but it will not light"));
                }
            }
        })
    }
    pub fn block_op_bound(&self, player: &Player, obj: &GameObject, click: Option<i32>) -> bool {
        return obj.get_id() == UndergroundPassDungeonFloor::SPIDER_NEST_RAILING().get();
    }
    pub fn on_op_bound<'a>(&'a self, player: &'a Player, obj: &'a GameObject, click: Option<i32>) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == UndergroundPassDungeonFloor::SPIDER_NEST_RAILING().get() {
                Functions::mes(&arr!([s("you search the bars")]));
                Functions::delay_1(3).await;
                if player.get_cache().has_key(&s("doll_of_iban")) || player.get_quest_stage(ServerConstantsQuests::UNDERGROUND_PASS) >= 7 || player.get_quest_stage(ServerConstantsQuests::UNDERGROUND_PASS) == -1 {
                    Functions::mes(&arr!([s("there's a gap big enough to squeeze through")]));
                    Functions::delay_1(3).await;
                    player.message(&s("would you like to try"));
                    let menu: i32 = Functions::multi(player, &arr!([s("nope"), s("yes, lets do it")])).await;
                    if menu == 1 {
                        player.message(&s("you squeeze through the old railings"));
                        if obj.get_direction() == 0 {
                            if obj.get_y() == player.get_y() {
                                player.teleport(obj.get_x(), obj.get_y() - 1);
                            } else {
                                player.teleport(obj.get_x(), obj.get_y());
                            }
                        }
                    }
                } else {
                    player.message(&s("but you can't quite squeeze through"));
                }
            }
        })
    }
}
