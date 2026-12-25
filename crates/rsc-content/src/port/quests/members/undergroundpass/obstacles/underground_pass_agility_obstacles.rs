// Translated from com.openrsc.server.plugins.authentic.quests.members.undergroundpass.obstacles.UndergroundPassAgilityObstacles by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub UndergroundPassAgilityObstacles(UndergroundPassAgilityObstaclesFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.undergroundpass.obstacles.UndergroundPassAgilityObstacles" [OpLocTrigger] {
    }
    methods {
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| UndergroundPassAgilityObstacles::of(this).block_op_loc(player, obj, command);
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, command| UndergroundPassAgilityObstacles::of(this).on_op_loc(player, obj, command);
    }
}

impl UndergroundPassAgilityObstacles {
    pub const NORTH_STONE_STEP: i32 = 889;
    pub const SOUTH_STONE_STEP: i32 = 921;
    pub const FIRST_REMAINING_BRIDGE: i32 = 891;
    #[allow(non_snake_case)]
    pub fn LEDGES() -> &'static Field<Array<i32>> {
        static_field!(Array<i32> = arr!([862, 864, 863, 872, 865, 866]))
    }
    #[allow(non_snake_case)]
    pub fn STONE_JUMP_BRIDGES() -> &'static Field<Array<i32>> {
        static_field!(Array<i32> = arr!([898, 892, 896, 910, 906, 908, 902, 904, 900, 894]))
    }
    #[allow(non_snake_case)]
    pub fn STONE_REMAINING_BRIDGES() -> &'static Field<Array<i32>> {
        static_field!(Array<i32> = arr!([893, 907, 905, 909, 903, 901, 895, 899, 897]))
    }
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        return Functions::in_array(obj.get_id(), &UndergroundPassAgilityObstacles::LEDGES().get()) || Functions::in_array(obj.get_id(), &UndergroundPassAgilityObstacles::STONE_JUMP_BRIDGES().get()) || Functions::in_array(obj.get_id(), &UndergroundPassAgilityObstacles::STONE_REMAINING_BRIDGES().get()) || obj.get_id() == UndergroundPassAgilityObstacles::FIRST_REMAINING_BRIDGE || obj.get_id() == UndergroundPassAgilityObstacles::NORTH_STONE_STEP || obj.get_id() == UndergroundPassAgilityObstacles::SOUTH_STONE_STEP;
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if Functions::in_array(obj.get_id(), &UndergroundPassAgilityObstacles::LEDGES().get()) {
                Functions::mes(&arr!([s("you climb the ledge")]));
                Functions::delay_1(3).await;
                if self.succeed(player, 1) {
                    match obj.get_id() {
                        862 => {
                            player.teleport(730, 3494);
                        }
                        864 => {
                            player.teleport(if player.get_quest_stage(ServerConstantsQuests::UNDERGROUND_PASS) >= 4 || player.get_quest_stage(ServerConstantsQuests::UNDERGROUND_PASS) == -1 { 751 } else { 734 }, 3496);
                        }
                        863 => {
                            player.teleport(763, 3442);
                        }
                        872 => {
                            player.teleport(if player.get_quest_stage(ServerConstantsQuests::UNDERGROUND_PASS) >= 4 || player.get_quest_stage(ServerConstantsQuests::UNDERGROUND_PASS) == -1 { 765 } else { 748 }, 3497);
                        }
                        865 => {
                            player.teleport(728, 3499);
                        }
                        866 => {
                            player.teleport(if player.get_quest_stage(ServerConstantsQuests::UNDERGROUND_PASS) >= 4 || player.get_quest_stage(ServerConstantsQuests::UNDERGROUND_PASS) == -1 { 755 } else { 738 }, 3501);
                        }
                        _ => {}
                    }
                    player.message(&s("you drop down to the cave floor"));
                } else {
                    player.message(&s("but you loose your footing"));
                    player.damage(2);
                    Functions::say_3(player, &null(), &arr!([s("aargh")])).await;
                }
            } else if obj.get_id() == UndergroundPassAgilityObstacles::NORTH_STONE_STEP {
                if player.get_quest_stage(ServerConstantsQuests::UNDERGROUND_PASS) == 4 {
                    self.fail_black_area_obstacle(player, obj).await;
                } else {
                    Functions::mes(&arr!([s("you walk down the stone steps")]));
                    Functions::delay_1(3).await;
                    player.teleport(766, 585);
                }
            } else if obj.get_id() == UndergroundPassAgilityObstacles::SOUTH_STONE_STEP {
                Functions::mes(&arr!([s("you walk down the steps")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("they lead to a ladder, you climb down")]));
                Functions::delay_1(3).await;
                player.teleport(739, 667);
            } else if obj.get_id() == UndergroundPassAgilityObstacles::FIRST_REMAINING_BRIDGE {
                Functions::mes(&arr!([s("you attempt to walk over the remaining bridge..")]));
                Functions::delay_1(3).await;
                if player.get_quest_stage(ServerConstantsQuests::UNDERGROUND_PASS) == 4 {
                    self.fail_black_area_obstacle(player, obj).await;
                } else {
                    if self.succeed(player, 1) {
                        if obj.get_x() == player.get_x() + 1 {
                            player.teleport(776, obj.get_y());
                        } else {
                            player.teleport(773, obj.get_y());
                        }
                        player.message(&s("..you manage to cross safley"));
                    } else {
                        self.fail_black_area_obstacle(player, obj).await;
                    }
                }
            } else if Functions::in_array(obj.get_id(), &UndergroundPassAgilityObstacles::STONE_REMAINING_BRIDGES().get()) || Functions::in_array(obj.get_id(), &UndergroundPassAgilityObstacles::STONE_JUMP_BRIDGES().get()) {
                if Functions::in_array(obj.get_id(), &UndergroundPassAgilityObstacles::STONE_JUMP_BRIDGES().get()) {
                    Functions::mes(&arr!([s("you attempt to jump across the gap..")]));
                    Functions::delay_1(3).await;
                } else {
                    Functions::mes(&arr!([s("you attempt to walk over the remaining bridge..")]));
                    Functions::delay_1(3).await;
                }
                if self.succeed(player, 1) {
                    if obj.get_x() == player.get_x() + 1 {
                        player.teleport(obj.get_x() + 3, obj.get_y());
                    } else if obj.get_x() == player.get_x() - 3 {
                        player.teleport(obj.get_x() - 1, obj.get_y());
                    } else if obj.get_y() == player.get_y() + 1 {
                        player.teleport(obj.get_x(), obj.get_y() + 3);
                    } else if obj.get_y() == player.get_y() - 3 {
                        player.teleport(obj.get_x(), obj.get_y() - 1);
                    }
                    player.message(&s("..you manage to cross safley"));
                } else {
                    self.fail_black_area_obstacle(player, obj).await;
                }
                player.get_world().get_server().get_game_event_handler().add(&UndergroundPassMessages::new(&player.get_world(), player, 640 * DataConversions::random(5, 25)));
            }
        })
    }
    pub fn succeed(&self, player: &Player, req: i32) -> bool {
        return Formulae::calc_production_successful_legacy(req, player.get_skills().get_level(Skill::AGILITY().get().id().unwrap()), false, req + 70);
    }
    pub fn fail_black_area_obstacle<'a>(&'a self, player: &'a Player, obj: &'a GameObject) -> Later<'a, ()> {
        Box::pin(async move {
            player.message(&s("..but you slip and tumble into the darkness"));
            self.fall_teleport_location(player, obj);
            player.damage(Functions::get_current_level(player, Skill::HITS().get().id().unwrap()) / 5 + 5);
            Functions::say_3(player, &null(), &arr!([s("ouch!")])).await;
            if player.get_quest_stage(ServerConstantsQuests::UNDERGROUND_PASS) >= 4 {
                if player.get_quest_stage(ServerConstantsQuests::UNDERGROUND_PASS) == 4 {
                    player.update_quest_stage(ServerConstantsQuests::UNDERGROUND_PASS, 5);
                }
                let koftik: Npc = Functions::ifnearvisnpc(player, NpcId::KOFTIK_RECOVERED.id(), 10);
                if !koftik.is_null() && (!player.get_cache().has_key(&s("advised_koftik")) || !player.get_cache().get_boolean(&s("advised_koftik")).unwrap()) {
                    Functions::npcsay(player, &koftik, &arr!([s("traveller is that you?.. my friend on a mission")])).await;
                    Functions::say_3(player, &koftik, &arr!([s("koftik, you're still here, you should leave")])).await;
                    Functions::npcsay(player, &koftik, &arr!([s("leave?...leave?..this is my home now"), s("home with my lord, he talks to me, he's my friend")])).await;
                    player.message(&s("koftik seems to be in a weak state of mind"));
                    Functions::say_3(player, &koftik, &arr!([s("koftik you really should leave these caverns")])).await;
                    Functions::npcsay(player, &koftik, &arr!([s("not now, we're all the same down here"), s("now there's just you and those dwarfs to be converted")])).await;
                    Functions::say_3(player, &koftik, &arr!([s("dwarfs?")])).await;
                    Functions::npcsay(player, &koftik, &arr!([s("foolish dwarfs, still believing that they can resist"), s("no one resists iban, go traveller"), s("the dwarfs to the south, they're not safe in the south"), s("we'll show them, go slay them m'lord"), s("he'll be so proud, that's all i want")])).await;
                    Functions::say_3(player, &koftik, &arr!([s("i'll pray for you")])).await;
                    player.get_cache().store(&s("advised_koftik"), Some(true));
                }
            }
        })
    }
    pub fn fall_teleport_location(&self, player: &Player, obj: &GameObject) {
        match obj.get_id() {
            UndergroundPassAgilityObstacles::NORTH_STONE_STEP | UndergroundPassAgilityObstacles::FIRST_REMAINING_BRIDGE => {
                player.teleport(738, 584);
            }
            898 => {
                player.teleport(756, 591);
            }
            893 => {
                player.teleport(753, 608);
            }
            892 => {
                player.teleport(734, 596);
            }
            896 => {
                player.teleport(734, 610);
            }
            910 => {
                player.teleport(734, 662);
            }
            907 => {
                player.teleport(733, 646);
            }
            906 => {
                player.teleport(731, 639);
            }
            905 | 904 => {
                player.teleport(742, 630);
            }
            908 => {
                player.teleport(760, 638);
            }
            909 => {
                player.teleport(745, 656);
            }
            902 => {
                player.teleport(759, 664);
            }
            903 => {
                player.teleport(761, 613);
            }
            901 => {
                player.teleport(727, 617);
            }
            895 => {
                player.teleport(727, 618);
            }
            899 => {
                player.teleport(734, 619);
            }
            900 => {
                player.teleport(734, 666);
            }
            894 => {
                player.teleport(763, 613);
            }
            897 => {
                player.teleport(753, 585);
            }
            _ => {}
        }
    }
}
