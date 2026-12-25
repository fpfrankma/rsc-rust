// Translated from com.openrsc.server.plugins.authentic.quests.members.undergroundpass.obstacles.UndergroundPassObstaclesMap2 by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub UndergroundPassObstaclesMap2(UndergroundPassObstaclesMap2Fields): Obj, "com.openrsc.server.plugins.authentic.quests.members.undergroundpass.obstacles.UndergroundPassObstaclesMap2" [OpLocTrigger, OpBoundTrigger] {
    }
    methods {
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| UndergroundPassObstaclesMap2::of(this).block_op_loc(player, obj, command);
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, command| UndergroundPassObstaclesMap2::of(this).on_op_loc(player, obj, command);
        OP_BOUND_TRIGGER_BLOCK_OP_BOUND: fn(&Obj, &Player, &GameObject, Option<i32>) -> bool = |this, player, obj, click| UndergroundPassObstaclesMap2::of(this).block_op_bound(player, obj, click);
        OP_BOUND_TRIGGER_ON_OP_BOUND: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, Option<i32>) -> Later<'b, ()> = |this, player, obj, click| UndergroundPassObstaclesMap2::of(this).on_op_bound(player, obj, click);
    }
}

impl UndergroundPassObstaclesMap2 {
    #[allow(non_snake_case)]
    pub fn PILE_OF_MUD_MAP_LEVEL_2() -> &'static Field<Array<i32>> {
        static_field!(Array<i32> = arr!([841, 843, 844, 845, 846, 847]))
    }
    #[allow(non_snake_case)]
    pub fn CRATE() -> &'static Field<i32> {
        static_field!(i32 = 868)
    }
    #[allow(non_snake_case)]
    pub fn RAILINGS() -> &'static Field<Array<i32>> {
        static_field!(Array<i32> = arr!([167, 170, 169, 168]))
    }
    #[allow(non_snake_case)]
    pub fn DUG_UP_SOIL() -> &'static Field<Array<i32>> {
        static_field!(Array<i32> = arr!([839, 840]))
    }
    #[allow(non_snake_case)]
    pub fn LEDGE() -> &'static Field<i32> {
        static_field!(i32 = 837)
    }
    #[allow(non_snake_case)]
    pub fn WALL_GRILL_EAST() -> &'static Field<i32> {
        static_field!(i32 = 836)
    }
    #[allow(non_snake_case)]
    pub fn WALL_GRILL_WEST() -> &'static Field<i32> {
        static_field!(i32 = 838)
    }
    #[allow(non_snake_case)]
    pub fn ROCKS() -> &'static Field<Array<i32>> {
        static_field!(Array<i32> = arr!([849, 850, 851, 852, 860, 853, 854, 855, 859, 857, 858]))
    }
    #[allow(non_snake_case)]
    pub fn HIJACK_ROCK() -> &'static Field<i32> {
        static_field!(i32 = 856)
    }
    #[allow(non_snake_case)]
    pub fn PASSAGE() -> &'static Field<i32> {
        static_field!(i32 = 873)
    }
    #[allow(non_snake_case)]
    pub fn CAGE_REMAINS() -> &'static Field<i32> {
        static_field!(i32 = 871)
    }
    #[allow(non_snake_case)]
    pub fn GATE_OF_IBAN() -> &'static Field<i32> {
        static_field!(i32 = 722)
    }
    #[allow(non_snake_case)]
    pub fn FLAMES_OF_ZAMORAK() -> &'static Field<i32> {
        static_field!(i32 = 830)
    }
    #[allow(non_snake_case)]
    pub fn GATE_OF_ZAMORAK() -> &'static Field<i32> {
        static_field!(i32 = 875)
    }
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        return Functions::in_array(obj.get_id(), &UndergroundPassObstaclesMap2::PILE_OF_MUD_MAP_LEVEL_2().get()) || obj.get_id() == UndergroundPassObstaclesMap2::CRATE().get() || Functions::in_array(obj.get_id(), &UndergroundPassObstaclesMap2::DUG_UP_SOIL().get()) || obj.get_id() == UndergroundPassObstaclesMap2::LEDGE().get() || obj.get_id() == UndergroundPassObstaclesMap2::WALL_GRILL_EAST().get() || obj.get_id() == UndergroundPassObstaclesMap2::WALL_GRILL_WEST().get() || Functions::in_array(obj.get_id(), &UndergroundPassObstaclesMap2::ROCKS().get()) || obj.get_id() == UndergroundPassObstaclesMap2::HIJACK_ROCK().get() || obj.get_id() == UndergroundPassObstaclesMap2::PASSAGE().get() || obj.get_id() == UndergroundPassObstaclesMap2::CAGE_REMAINS().get() || obj.get_id() == UndergroundPassObstaclesMap2::GATE_OF_IBAN().get() || obj.get_id() == UndergroundPassObstaclesMap2::FLAMES_OF_ZAMORAK().get() || obj.get_id() == UndergroundPassObstaclesMap2::GATE_OF_ZAMORAK().get();
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if Functions::in_array(obj.get_id(), &UndergroundPassObstaclesMap2::PILE_OF_MUD_MAP_LEVEL_2().get()) {
                if obj.get_id() == UndergroundPassObstaclesMap2::PILE_OF_MUD_MAP_LEVEL_2().get().at(0) {
                    Functions::mes(&arr!([s("you climb the pile of mud...")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("it leads to a small tunnel...")]));
                    Functions::delay_1(3).await;
                    player.teleport(727, 3448);
                    player.message(&s("..ending at the well entrance"));
                } else if obj.get_id() == UndergroundPassObstaclesMap2::PILE_OF_MUD_MAP_LEVEL_2().get().at(1) {
                    Functions::mes(&arr!([s("you climb the pile of mud")]));
                    Functions::delay_1(3).await;
                    player.teleport(753, 3481);
                } else if obj.get_id() == UndergroundPassObstaclesMap2::PILE_OF_MUD_MAP_LEVEL_2().get().at(2) {
                    Functions::mes(&arr!([s("you climb the pile of mud")]));
                    Functions::delay_1(3).await;
                    player.teleport(753, 3475);
                } else if obj.get_id() == UndergroundPassObstaclesMap2::PILE_OF_MUD_MAP_LEVEL_2().get().at(3) {
                    Functions::mes(&arr!([s("you climb the pile of mud")]));
                    Functions::delay_1(3).await;
                    player.teleport(743, 3483);
                } else if obj.get_id() == UndergroundPassObstaclesMap2::PILE_OF_MUD_MAP_LEVEL_2().get().at(4) {
                    Functions::mes(&arr!([s("you climb the pile of mud")]));
                    Functions::delay_1(3).await;
                    player.teleport(740, 3476);
                } else if obj.get_id() == UndergroundPassObstaclesMap2::PILE_OF_MUD_MAP_LEVEL_2().get().at(5) {
                    Functions::mes(&arr!([s("you climb the pile of mud")]));
                    Functions::delay_1(3).await;
                    player.teleport(735, 3478);
                }
            } else if obj.get_id() == UndergroundPassObstaclesMap2::CRATE().get() {
                Functions::mes(&arr!([s("you search the crate")]));
                Functions::delay_1(3).await;
                if !player.get_cache().has_key(&s("crate_food")) {
                    player.message(&s("inside you find some food"));
                    Functions::give(player, ItemId::SALMON.id(), 2);
                    Functions::give(player, ItemId::MEAT_PIE.id(), 2);
                    player.get_cache().store(&s("crate_food"), Some(true));
                } else {
                    player.message(&s("but you find nothing"));
                }
            } else if Functions::in_array(obj.get_id(), &UndergroundPassObstaclesMap2::DUG_UP_SOIL().get()) {
                Functions::mes(&arr!([s("under the soil is a tunnel")]));
                Functions::delay_1(3).await;
                player.message(&s("would you like to enter?"));
                let menu: i32 = Functions::multi(player, &arr!([s("no, im scared of small spaces"), s("yep, let's do it")])).await;
                if menu == 1 {
                    Functions::mes(&arr!([s("you climb into the small tunnel")]));
                    Functions::delay_1(3).await;
                    if obj.get_id() == UndergroundPassObstaclesMap2::DUG_UP_SOIL().get().at(1) {
                        player.teleport(745, 3457);
                    } else {
                        player.teleport(747, 3470);
                    }
                    player.message(&s("and crawl into a small dark passage"));
                }
            } else if obj.get_id() == UndergroundPassObstaclesMap2::LEDGE().get() {
                if command.equals_ignore_case(&s("climb up")) {
                    player.message(&s("you climb the ledge"));
                    if DataConversions::get_random().below(10) <= 1 {
                        player.message(&s("but you slip"));
                        player.damage(Functions::get_current_level(player, Skill::HITS().get().id().unwrap()) / 42 + 1);
                        Functions::say_3(player, &null(), &arr!([s("aargh")])).await;
                    } else {
                        player.teleport(764, 3463);
                    }
                } else {
                    player.message(&s("you take a few paces back..."));
                    player.message(&s("and run torwards the ledge..."));
                    player.teleport(764, 3461);
                    Functions::delay_1(3).await;
                    player.message(&s("you land way short of the other platform"));
                    player.damage(Functions::get_current_level(player, Skill::HITS().get().id().unwrap()) / 5 + 5);
                    player.teleport(764, 3467);
                    Functions::say_3(player, &null(), &arr!([s("ooof")])).await;
                }
            } else if obj.get_id() == UndergroundPassObstaclesMap2::WALL_GRILL_EAST().get() {
                if !player.get_cache().has_key(&s("rope_wall_grill")) {
                    Functions::mes(&arr!([s("the wall grill is too high")]));
                    Functions::delay_1(3).await;
                    player.message(&s("you can't quite reach"));
                } else {
                    Functions::mes(&arr!([s("you use the rope tied to the grill to pull yourself up")]));
                    Functions::delay_1(3).await;
                    player.message(&s("you then climb across the grill to the otherside"));
                    player.teleport(762, 3472);
                }
            } else if obj.get_id() == UndergroundPassObstaclesMap2::WALL_GRILL_WEST().get() {
                Functions::mes(&arr!([s("you climb across the grill to the otherside")]));
                Functions::delay_1(3).await;
                player.teleport(766, 3463);
            } else if Functions::in_array(obj.get_id(), &UndergroundPassObstaclesMap2::ROCKS().get()) {
                match obj.get_id() {
                    859 | 858 => {
                        UndergroundPassObstaclesMap1::do_rock(obj, player, Functions::get_current_level(player, Skill::HITS().get().id().unwrap()) / 5 + 5, false, 5).await;
                    }
                    854 | 853 | 855 | 857 => {
                        UndergroundPassObstaclesMap1::do_rock(obj, player, Functions::get_current_level(player, Skill::HITS().get().id().unwrap()) / 5 + 5, false, 4).await;
                    }
                    852 => {
                        UndergroundPassObstaclesMap1::do_rock(obj, player, Functions::get_current_level(player, Skill::HITS().get().id().unwrap()) / 5 + 5, false, 3).await;
                    }
                    851 => {
                        UndergroundPassObstaclesMap1::do_rock(obj, player, Functions::get_current_level(player, Skill::HITS().get().id().unwrap()) / 5 + 5, false, 2).await;
                    }
                    _ => {
                        UndergroundPassObstaclesMap1::do_rock(obj, player, Functions::get_current_level(player, Skill::HITS().get().id().unwrap()) / 5 + 5, false, 1).await;
                    }
                }
            } else if obj.get_id() == UndergroundPassObstaclesMap2::HIJACK_ROCK().get() {
                player.message(&s("you climb onto the rock"));
                if DataConversions::get_random().below(5) == 4 {
                    player.message(&s("but you slip"));
                    player.damage(Functions::get_current_level(player, Skill::HITS().get().id().unwrap()) / 5 + 5);
                    player.teleport(734, 3483);
                    Functions::say_3(player, &null(), &arr!([s("aargh")])).await;
                } else {
                    if player.get_x() == 734 {
                        player.teleport(735, 3479);
                    } else {
                        player.teleport(734, 3480);
                    }
                    player.message(&s("and step down the other side"));
                }
            } else if obj.get_id() == UndergroundPassObstaclesMap2::PASSAGE().get() {
                Functions::mes(&arr!([s("you walk down the passage way")]));
                Functions::delay_1(3).await;
                player.message(&s("you step on a pressure trigger"));
                player.message(&s("it's a trap"));
                if obj.get_x() == 737 || obj.get_x() == 735 {
                    player.teleport(737, 3489);
                } else if obj.get_x() == 733 {
                    player.teleport(733, 3489);
                }
                player.get_world().replace_game_object(obj, &GameObject::new_5(&obj.get_world(), &obj.get_location(), 826, obj.get_direction(), obj.get_type()));
                player.get_world().delayed_spawn_object(&obj.get_loc(), 5000);
                player.damage(Functions::get_current_level(player, Skill::HITS().get().id().unwrap()) / 5 + 5);
                Functions::say_3(player, &null(), &arr!([s("aaarghh")])).await;
            } else if obj.get_id() == UndergroundPassObstaclesMap2::CAGE_REMAINS().get() {
                if player.get_quest_stage(ServerConstantsQuests::UNDERGROUND_PASS) >= 5 || player.get_quest_stage(ServerConstantsQuests::UNDERGROUND_PASS) == -1 {
                    Functions::mes(&arr!([s("you search the cage remains")]));
                    Functions::delay_1(3).await;
                    player.message(&s("nothing remains"));
                    return;
                }
                if !player.get_carried_items().has_catalog_id_2(ItemId::UNDERGROUND_PASS_UNICORN_HORN.id(), &Optional::<Option<bool>>::empty()) {
                    Functions::delay_1(3).await;
                    player.message(&s("all that remains is a damaged horn"));
                    Functions::give(player, ItemId::UNDERGROUND_PASS_UNICORN_HORN.id(), 1);
                } else {
                    player.message(&s("nothing remains"));
                }
            } else if obj.get_id() == UndergroundPassObstaclesMap2::GATE_OF_IBAN().get() {
                player.message(&s("you pull on the great door"));
                if player.get_cache().has_key(&s("flames_of_zamorak1")) && player.get_cache().has_key(&s("flames_of_zamorak2")) && (player.get_cache().has_key(&s("flames_of_zamorak3")) && player.get_cache().get_int(&s("flames_of_zamorak3")) >= 2) || Functions::at_quest_stages(player, ServerConstantsQuests::UNDERGROUND_PASS, &arr!([7, 8, -1])) {
                    Functions::mes(&arr!([s("from behind the door you hear cry's and moans")]));
                    Functions::delay_1(3).await;
                    player.message(&s("the door slowly creeks open"));
                    Functions::changeloc(obj, &GameObject::new_5(&obj.get_world(), &obj.get_location(), 723, obj.get_direction(), obj.get_type()));
                    Functions::addloc_3(&obj.get_world(), &obj.get_loc(), 3000);
                    player.teleport(766, 3417);
                    Functions::delay_1(2).await;
                    player.teleport(770, 3417);
                    player.message(&s("you walk into the darkness"));
                } else {
                    player.message(&s("the door refuses to open"));
                }
            } else if obj.get_id() == UndergroundPassObstaclesMap2::GATE_OF_ZAMORAK().get() {
                Functions::changeloc(obj, &GameObject::new_5(&obj.get_world(), &obj.get_location(), 723, obj.get_direction(), obj.get_type()));
                Functions::addloc_3(&obj.get_world(), &obj.get_loc(), 3000);
                player.teleport(766, 3417);
                Functions::mes(&arr!([s("you open the huge wooden door")]));
                Functions::delay_1(3).await;
                player.teleport(763, 3417);
                player.message(&s("and walk through"));
            } else if obj.get_id() == UndergroundPassObstaclesMap2::FLAMES_OF_ZAMORAK().get() {
                Functions::mes(&arr!([s("you search the stone structure")]));
                Functions::delay_1(3).await;
                player.message(&s("on the side you find an old inscription"));
                player.message(&s("it reads..."));
                ActionSender::send_box(player, &s("@red@While I sense the soft beating of a good heart I will not open% %@red@Feed me three crests of the blessed warriors, and the%@red@creatures remains% %@red@Throw them to me as an offering, a gift of hatred, a token% %@red@Then finally rejoice as all goodness dies in my flames"), true);
            }
        })
    }
    pub fn block_op_bound(&self, player: &Player, obj: &GameObject, click: Option<i32>) -> bool {
        return Functions::in_array(obj.get_id(), &UndergroundPassObstaclesMap2::RAILINGS().get());
    }
    pub fn on_op_bound<'a>(&'a self, player: &'a Player, obj: &'a GameObject, click: Option<i32>) -> Later<'a, ()> {
        Box::pin(async move {
            if Functions::in_array(obj.get_id(), &UndergroundPassObstaclesMap2::RAILINGS().get()) {
                if click.unwrap() == 0 {
                    if obj.get_id() == 168 {
                        Functions::mes(&arr!([s("the cage door has been sealed shut")]));
                        Functions::delay_1(3).await;
                        player.message(&s("the poor unicorn can't escape"));
                        return;
                    }
                    player.message(&s("you attempt to pick the lock"));
                    if obj.get_id() == 169 && Functions::get_current_level(player, Skill::THIEVING().get().id().unwrap()) < 50 {
                        player.message(&s("you need a level of 50 thieving to pick this lock"));
                        return;
                    }
                    player.message(&s("You manage to pick the lock"));
                    player.message(&s("you walk through"));
                    if obj.get_direction() == 0 {
                        if obj.get_y() == player.get_y() {
                            player.teleport(obj.get_x(), obj.get_y() - 1);
                        } else {
                            player.teleport(obj.get_x(), obj.get_y());
                        }
                    }
                    if obj.get_direction() == 1 {
                        if obj.get_x() == player.get_x() {
                            player.teleport(obj.get_x() - 1, obj.get_y());
                        } else {
                            player.teleport(obj.get_x(), obj.get_y());
                        }
                    }
                    player.inc_exp(Skill::THIEVING().get().id().unwrap(), 15, true);
                    Functions::delay_1(3).await;
                    player.message(&s("the cage slams shut behind you"));
                } else if click.unwrap() == 1 {
                    if obj.get_id() == 168 {
                        Functions::mes(&arr!([s("you search the cage")]));
                        Functions::delay_1(3).await;
                        if !player.get_carried_items().has_catalog_id_2(ItemId::RAILING.id(), &Optional::of(&Some(false))) {
                            player.message(&s("you find a loose railing lying on the floor"));
                            Functions::give(player, ItemId::RAILING.id(), 1);
                        } else {
                            player.message(&s("but you find nothing"));
                        }
                        return;
                    }
                    player.message(&s("the cage has been locked"));
                }
            }
        })
    }
}
