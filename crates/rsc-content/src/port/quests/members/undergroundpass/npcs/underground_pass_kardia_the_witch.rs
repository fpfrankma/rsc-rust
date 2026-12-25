// Translated from com.openrsc.server.plugins.authentic.quests.members.undergroundpass.npcs.UndergroundPassKardiaTheWitch by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub UndergroundPassKardiaTheWitch(UndergroundPassKardiaTheWitchFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.undergroundpass.npcs.UndergroundPassKardiaTheWitch" [OpLocTrigger, OpBoundTrigger, TakeObjTrigger, UseBoundTrigger] {
    }
    methods {
        OP_BOUND_TRIGGER_BLOCK_OP_BOUND: fn(&Obj, &Player, &GameObject, Option<i32>) -> bool = |this, player, obj, click| UndergroundPassKardiaTheWitch::of(this).block_op_bound(player, obj, click);
        OP_BOUND_TRIGGER_ON_OP_BOUND: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, Option<i32>) -> Later<'b, ()> = |this, player, obj, click| UndergroundPassKardiaTheWitch::of(this).on_op_bound(player, obj, click);
        TAKE_OBJ_TRIGGER_BLOCK_TAKE_OBJ: fn(&Obj, &Player, &GroundItem) -> bool = |this, player, i| UndergroundPassKardiaTheWitch::of(this).block_take_obj(player, i);
        TAKE_OBJ_TRIGGER_ON_TAKE_OBJ: for<'b> fn(&'b Obj, &'b Player, &'b GroundItem) -> Later<'b, ()> = |this, player, i| UndergroundPassKardiaTheWitch::of(this).on_take_obj(player, i);
        USE_BOUND_TRIGGER_BLOCK_USE_BOUND: fn(&Obj, &Player, &GameObject, &Item) -> bool = |this, player, obj, item| UndergroundPassKardiaTheWitch::of(this).block_use_bound(player, obj, item);
        USE_BOUND_TRIGGER_ON_USE_BOUND: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Item) -> Later<'b, ()> = |this, player, obj, item| UndergroundPassKardiaTheWitch::of(this).on_use_bound(player, obj, item);
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| UndergroundPassKardiaTheWitch::of(this).block_op_loc(player, obj, command);
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, command| UndergroundPassKardiaTheWitch::of(this).on_op_loc(player, obj, command);
    }
}

impl UndergroundPassKardiaTheWitch {
    #[allow(non_snake_case)]
    pub fn WITCH_RAILING() -> &'static Field<i32> {
        static_field!(i32 = 172)
    }
    #[allow(non_snake_case)]
    pub fn WITCH_DOOR() -> &'static Field<i32> {
        static_field!(i32 = 173)
    }
    #[allow(non_snake_case)]
    pub fn WITCH_CHEST() -> &'static Field<i32> {
        static_field!(i32 = 885)
    }
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_op_bound(&self, player: &Player, obj: &GameObject, click: Option<i32>) -> bool {
        return obj.get_id() == UndergroundPassKardiaTheWitch::WITCH_RAILING().get() || obj.get_id() == UndergroundPassKardiaTheWitch::WITCH_DOOR().get();
    }
    pub fn on_op_bound<'a>(&'a self, player: &'a Player, obj: &'a GameObject, click: Option<i32>) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == UndergroundPassKardiaTheWitch::WITCH_RAILING().get() {
                Functions::mes(&arr!([s("inside you see Kardia the witch")]));
                Functions::delay_1(3).await;
                player.message(&s("her appearence make's you feel quite ill"));
            } else if obj.get_id() == UndergroundPassKardiaTheWitch::WITCH_DOOR().get() {
                if click.unwrap() == 0 {
                    if player.get_cache().has_key(&s("kardia_cat")) {
                        player.message(&s("you open the door"));
                        Functions::do_door(obj, player);
                        Functions::mes(&arr!([s("and walk through")]));
                        Functions::delay_1(3).await;
                        player.message(&s("the witch is busy talking to the cat"));
                    } else {
                        let witch: Npc = Functions::ifnearvisnpc(player, NpcId::KARDIA_THE_WITCH.id(), 5);
                        player.message(&s("you reach to open the door"));
                        if !witch.is_null() {
                            Functions::npcsay(player, &witch, &arr!([s("get away...far away from here")])).await;
                            Functions::delay_1(2).await;
                            player.message(&s("the witch raises her hands above her"));
                            Functions::display_teleport_bubble(player, player.get_x(), player.get_y(), true);
                            player.damage(Functions::get_current_level(player, Skill::HITS().get().id().unwrap()) / 5 + 5);
                            Functions::npcsay(player, &witch, &arr!([s("haa haa.. die mortal")])).await;
                        } else {
                            player.message(&s("but nothing seems to happen"));
                        }
                    }
                } else if click.unwrap() == 1 {
                    if player.get_carried_items().has_catalog_id_2(ItemId::KARDIA_CAT.id(), &Optional::of(&Some(false))) && !player.get_cache().has_key(&s("kardia_cat")) {
                        Functions::mes(&arr!([s("you place the cat by the door")]));
                        Functions::delay_1(3).await;
                        player.get_carried_items().remove(&Item::new(ItemId::KARDIA_CAT.id()));
                        player.teleport(776, 3535);
                        Functions::mes(&arr!([s("you knock on the door and hide around the corner")]));
                        Functions::delay_1(3).await;
                        player.message(&s("the witch takes the cat inside"));
                        if !player.get_cache().has_key(&s("kardia_cat")) {
                            player.get_cache().store(&s("kardia_cat"), Some(true));
                        }
                    } else if player.get_cache().has_key(&s("kardia_cat")) {
                        Functions::mes(&arr!([s("there is no reply")]));
                        Functions::delay_1(3).await;
                        player.message(&s("inside you can hear the witch talking to her cat"));
                    } else {
                        Functions::mes(&arr!([s("you knock on the door")]));
                        Functions::delay_1(3).await;
                        player.message(&s("there is no reply"));
                    }
                }
            }
        })
    }
    pub fn block_take_obj(&self, player: &Player, i: &GroundItem) -> bool {
        return i.get_id() == ItemId::KARDIA_CAT.id() && player.get_carried_items().has_catalog_id_2(ItemId::KARDIA_CAT.id(), &Optional::of(&Some(false)));
    }
    pub fn on_take_obj<'a>(&'a self, player: &'a Player, i: &'a GroundItem) -> Later<'a, ()> {
        Box::pin(async move {
            if i.get_id() == ItemId::KARDIA_CAT.id() && player.get_carried_items().has_catalog_id_2(ItemId::KARDIA_CAT.id(), &Optional::of(&Some(false))) {
                Functions::mes(&arr!([s("it's not very nice to squeeze one cat into a satchel")]));
                Functions::delay_1(3).await;
                player.message(&s("...two's just plain cruel!"));
            }
        })
    }
    pub fn block_use_bound(&self, player: &Player, obj: &GameObject, item: &Item) -> bool {
        return obj.get_id() == UndergroundPassKardiaTheWitch::WITCH_DOOR().get() && item.get_catalog_id() == ItemId::KARDIA_CAT.id();
    }
    pub fn on_use_bound<'a>(&'a self, player: &'a Player, obj: &'a GameObject, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == UndergroundPassKardiaTheWitch::WITCH_DOOR().get() && item.get_catalog_id() == ItemId::KARDIA_CAT.id() {
                if !player.get_cache().has_key(&s("kardia_cat")) {
                    Functions::mes(&arr!([s("you place the cat by the door")]));
                    Functions::delay_1(3).await;
                    player.get_carried_items().remove(&Item::new(ItemId::KARDIA_CAT.id()));
                    player.teleport(776, 3535);
                    Functions::mes(&arr!([s("you knock on the door and hide around the corner")]));
                    Functions::delay_1(3).await;
                    player.message(&s("the witch takes the cat inside"));
                    if !player.get_cache().has_key(&s("kardia_cat")) {
                        player.get_cache().store(&s("kardia_cat"), Some(true));
                    }
                } else {
                    Functions::mes(&arr!([s("the witch is busy playing...")]));
                    Functions::delay_1(3).await;
                    player.message(&s("with her other cat"));
                }
            }
        })
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        return obj.get_id() == UndergroundPassKardiaTheWitch::WITCH_CHEST().get();
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == UndergroundPassKardiaTheWitch::WITCH_CHEST().get() {
                Functions::mes(&arr!([s("you search the chest")]));
                Functions::delay_1(3).await;
                if player.get_quest_stage(ServerConstantsQuests::UNDERGROUND_PASS) == 6 && !player.get_cache().has_key(&s("doll_of_iban")) {
                    player.message(&s("..inside you find a book a wooden doll.."));
                    player.message(&s("...and two potions"));
                    Functions::give(player, ItemId::A_DOLL_OF_IBAN.id(), 1);
                    Functions::give(player, ItemId::OLD_JOURNAL.id(), 1);
                    Functions::give(player, ItemId::FULL_SUPER_ATTACK_POTION.id(), 1);
                    Functions::give(player, ItemId::FULL_STAT_RESTORATION_POTION.id(), 1);
                    if !player.get_cache().has_key(&s("doll_of_iban")) {
                        player.get_cache().store(&s("doll_of_iban"), Some(true));
                    }
                } else {
                    player.message(&s("but you find nothing of interest"));
                }
            }
        })
    }
}
