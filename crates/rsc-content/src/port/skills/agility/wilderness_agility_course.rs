// Translated from com.openrsc.server.plugins.authentic.skills.agility.WildernessAgilityCourse by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub WildernessAgilityCourse(WildernessAgilityCourseFields): Obj, "com.openrsc.server.plugins.authentic.skills.agility.WildernessAgilityCourse" [OpLocTrigger] {
    }
    methods {
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| WildernessAgilityCourse::of(this).block_op_loc(player, obj, command);
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, command| WildernessAgilityCourse::of(this).on_op_loc(player, obj, command);
    }
}

impl WildernessAgilityCourse {
    pub const GATE: i32 = 703;
    pub const SECOND_GATE: i32 = 704;
    pub const WILD_PIPE: i32 = 705;
    pub const WILD_ROPESWING: i32 = 706;
    pub const STONE: i32 = 707;
    pub const LEDGE: i32 = 708;
    pub const VINE: i32 = 709;
    #[allow(non_snake_case)]
    pub fn obstacles() -> &'static Field<Set<Option<i32>>> {
        static_field!(Set<Option<i32>> = Set::<Option<i32>>::new_collection(&Arrays::as_list(&arr!([Some(WildernessAgilityCourse::WILD_PIPE), Some(WildernessAgilityCourse::WILD_ROPESWING), Some(WildernessAgilityCourse::STONE), Some(WildernessAgilityCourse::LEDGE)]))))
    }
    #[allow(non_snake_case)]
    pub fn lastObstacle() -> &'static Field<Option<i32>> {
        static_field!(Option<i32> = Some(WildernessAgilityCourse::VINE))
    }
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        return Functions::in_array_object_objects(&obj.get_id().obj(), &arr!([WildernessAgilityCourse::GATE.obj(), WildernessAgilityCourse::SECOND_GATE.obj(), WildernessAgilityCourse::WILD_PIPE.obj(), WildernessAgilityCourse::WILD_ROPESWING.obj(), WildernessAgilityCourse::STONE.obj(), WildernessAgilityCourse::LEDGE.obj(), WildernessAgilityCourse::VINE.obj()]));
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            let fail_rate: i32 = self.fail_rate();
            if obj.get_id() == WildernessAgilityCourse::GATE {
                if Functions::get_current_level(player, Skill::AGILITY().get().id().unwrap()) < 52 {
                    player.message(&s("You need an agility level of 52 to attempt balancing along the ridge"));
                    return;
                }
                player.message(&s("You go through the gate and try to edge over the ridge"));
                Functions::delay_1(2).await;
                Functions::teleport(player, 298, 130);
                Functions::delay_1(2).await;
                if fail_rate == 1 {
                    Functions::mes(&arr!([s("you lose your footing and fall into the wolf pit")]));
                    Functions::delay_1(3).await;
                    Functions::teleport(player, 300, 129);
                } else if fail_rate == 2 {
                    Functions::mes(&arr!([s("you lose your footing and fall into the wolf pit")]));
                    Functions::delay_1(3).await;
                    Functions::teleport(player, 296, 129);
                } else {
                    Functions::mes(&arr!([s("You skillfully balance across the ridge")]));
                    Functions::delay_1(3).await;
                    Functions::teleport(player, 298, 125);
                    player.inc_exp(Skill::AGILITY().get().id().unwrap(), 50, true);
                }
                return;
            } else if obj.get_id() == WildernessAgilityCourse::SECOND_GATE {
                player.message(&s("You go through the gate and try to edge over the ridge"));
                Functions::delay_1(2).await;
                Functions::teleport(player, 298, 130);
                Functions::delay_1(2).await;
                if fail_rate == 1 {
                    Functions::mes(&arr!([s("you lose your footing and fall into the wolf pit")]));
                    Functions::delay_1(3).await;
                    Functions::teleport(player, 300, 129);
                } else if fail_rate == 2 {
                    Functions::mes(&arr!([s("you lose your footing and fall into the wolf pit")]));
                    Functions::delay_1(3).await;
                    Functions::teleport(player, 296, 129);
                } else {
                    Functions::mes(&arr!([s("You skillfully balance across the ridge")]));
                    Functions::delay_1(3).await;
                    Functions::teleport(player, 298, 134);
                    player.inc_exp(Skill::AGILITY().get().id().unwrap(), 50, true);
                }
                return;
            }
            if player.get_fatigue() >= 150000 && !Functions::in_array_object_objects(&obj.get_id().obj(), &arr!([WildernessAgilityCourse::VINE.obj()])) {
                player.message(&s("you are too tired to train"));
                return;
            }
            let pass_obstacle: bool = self.succeed(player);
            match obj.get_id() {
                WildernessAgilityCourse::WILD_PIPE => {
                    player.message(&s("You squeeze through the pipe"));
                    Functions::delay_1(2).await;
                    Functions::teleport(player, 294, 112);
                    player.inc_exp(Skill::AGILITY().get().id().unwrap(), 50, true);
                    AgilityUtils::completed_obstacle(player, obj.get_id(), &WildernessAgilityCourse::obstacles().get(), WildernessAgilityCourse::lastObstacle().get(), 1500);
                    return;
                }
                WildernessAgilityCourse::WILD_ROPESWING => {
                    player.message(&s("You grab the rope and try and swing across"));
                    Functions::delay_1(2).await;
                    if pass_obstacle {
                        Functions::mes(&arr!([s("You skillfully swing across the hole")]));
                        Functions::delay_1(3).await;
                        Functions::boundary_teleport(player, &Point::location(292, 108));
                        player.inc_exp(Skill::AGILITY().get().id().unwrap(), 100, true);
                        AgilityUtils::completed_obstacle(player, obj.get_id(), &WildernessAgilityCourse::obstacles().get(), WildernessAgilityCourse::lastObstacle().get(), 1500);
                        return;
                    } else {
                        player.message(&s("Your hands slip and you fall to the level below"));
                        Functions::delay_1(2).await;
                    }
                    let damage: i32 = Math::round((player.get_skills().get_level(Skill::HITS().get().id().unwrap()) as f64) * 0.15) as i32;
                    Functions::teleport(player, 293, 2942);
                    player.message(&s("You land painfully on the spikes"));
                    Functions::say_3(player, &null(), &arr!([s("ouch")])).await;
                    player.damage(damage);
                    return;
                }
                WildernessAgilityCourse::STONE => {
                    player.message(&s("you stand on the stepping stones"));
                    Functions::delay_1(2).await;
                    if pass_obstacle {
                        Functions::boundary_teleport(player, &Point::location(293, 105));
                        Functions::delay().await;
                    } else {
                        player.message(&s("Your lose your footing and land in the lava"));
                        Functions::teleport(player, 292, 104);
                        let lava_damage: i32 = Math::round((player.get_skills().get_level(Skill::HITS().get().id().unwrap()) as f64) * 0.21) as i32;
                        player.damage(lava_damage);
                        return;
                    }
                    Functions::boundary_teleport(player, &Point::location(294, 104));
                    Functions::delay().await;
                    Functions::boundary_teleport(player, &Point::location(295, 104));
                    player.message(&s("and walk across"));
                    Functions::delay().await;
                    Functions::boundary_teleport(player, &Point::location(296, 105));
                    Functions::delay().await;
                    Functions::boundary_teleport(player, &Point::location(297, 106));
                    player.inc_exp(Skill::AGILITY().get().id().unwrap(), 80, true);
                    AgilityUtils::completed_obstacle(player, obj.get_id(), &WildernessAgilityCourse::obstacles().get(), WildernessAgilityCourse::lastObstacle().get(), 1500);
                    return;
                }
                WildernessAgilityCourse::LEDGE => {
                    player.message(&s("you stand on the ledge"));
                    Functions::delay_1(2).await;
                    if pass_obstacle {
                        Functions::boundary_teleport(player, &Point::location(296, 112));
                        Functions::delay().await;
                        player.message(&s("and walk across"));
                        Functions::boundary_teleport(player, &Point::location(297, 112));
                        Functions::delay().await;
                        Functions::boundary_teleport(player, &Point::location(298, 112));
                        Functions::delay().await;
                        Functions::boundary_teleport(player, &Point::location(299, 111));
                        Functions::delay().await;
                        Functions::boundary_teleport(player, &Point::location(300, 111));
                        Functions::delay().await;
                        Functions::boundary_teleport(player, &Point::location(301, 111));
                        player.inc_exp(Skill::AGILITY().get().id().unwrap(), 80, true);
                        AgilityUtils::completed_obstacle(player, obj.get_id(), &WildernessAgilityCourse::obstacles().get(), WildernessAgilityCourse::lastObstacle().get(), 1500);
                    } else {
                        player.message(&s("you lose your footing and fall to the level below"));
                        Functions::delay_1(2).await;
                        let ledge_damage: i32 = Math::round((player.get_skills().get_level(Skill::HITS().get().id().unwrap()) as f64) * 0.25) as i32;
                        Functions::teleport(player, 298, 2945);
                        player.message(&s("You land painfully on the spikes"));
                        Functions::say_3(player, &null(), &arr!([s("ouch")])).await;
                        player.damage(ledge_damage);
                    }
                    return;
                }
                WildernessAgilityCourse::VINE => {
                    player.message(&s("You climb up the cliff"));
                    Functions::delay_1(2).await;
                    Functions::boundary_teleport(player, &Point::location(305, 118));
                    Functions::delay().await;
                    Functions::boundary_teleport(player, &Point::location(304, 119));
                    Functions::delay().await;
                    Functions::boundary_teleport(player, &Point::location(304, 120));
                    player.inc_exp(Skill::AGILITY().get().id().unwrap(), 80, true);
                    AgilityUtils::completed_obstacle(player, obj.get_id(), &WildernessAgilityCourse::obstacles().get(), WildernessAgilityCourse::lastObstacle().get(), 1500);
                    return;
                }
                _ => {}
            }
        })
    }
    pub fn succeed(&self, player: &Player) -> bool {
        return Formulae::calc_production_successful_legacy_5(52, Functions::get_current_level(player, Skill::AGILITY().get().id().unwrap()), false, 77, 4);
    }
    pub fn fail_rate(&self) -> i32 {
        return Functions::random(1, 5);
    }
}
