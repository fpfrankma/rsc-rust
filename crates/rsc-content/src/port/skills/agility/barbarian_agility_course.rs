// Translated from com.openrsc.server.plugins.authentic.skills.agility.BarbarianAgilityCourse by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub BarbarianAgilityCourse(BarbarianAgilityCourseFields): Obj, "com.openrsc.server.plugins.authentic.skills.agility.BarbarianAgilityCourse" [OpBoundTrigger, OpLocTrigger] {
    }
    methods {
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| BarbarianAgilityCourse::of(this).block_op_loc(player, obj, command);
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, command| BarbarianAgilityCourse::of(this).on_op_loc(player, obj, command);
        OP_BOUND_TRIGGER_BLOCK_OP_BOUND: fn(&Obj, &Player, &GameObject, Option<i32>) -> bool = |this, player, obj, click| BarbarianAgilityCourse::of(this).block_op_bound(player, obj, click);
        OP_BOUND_TRIGGER_ON_OP_BOUND: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, Option<i32>) -> Later<'b, ()> = |this, player, obj, click| BarbarianAgilityCourse::of(this).on_op_bound(player, obj, click);
    }
}

impl BarbarianAgilityCourse {
    pub const LOW_WALL: i32 = 163;
    pub const LOW_WALL2: i32 = 164;
    pub const LEDGE: i32 = 678;
    pub const NET: i32 = 677;
    pub const LOG: i32 = 676;
    pub const PIPE: i32 = 671;
    pub const BACK_PIPE: i32 = 672;
    pub const SWING: i32 = 675;
    pub const HANDHOLDS: i32 = 679;
    #[allow(non_snake_case)]
    pub fn obstacles() -> &'static Field<Set<Option<i32>>> {
        static_field!(Set<Option<i32>> = Set::<Option<i32>>::new_collection(&Arrays::as_list(&arr!([Some(BarbarianAgilityCourse::SWING), Some(BarbarianAgilityCourse::LOG), Some(BarbarianAgilityCourse::NET), Some(BarbarianAgilityCourse::LEDGE), Some(BarbarianAgilityCourse::LOW_WALL)]))))
    }
    #[allow(non_snake_case)]
    pub fn lastObstacle() -> &'static Field<Option<i32>> {
        static_field!(Option<i32> = Some(BarbarianAgilityCourse::LOW_WALL2))
    }
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        return Functions::in_array_object_objects(&obj.get_id().obj(), &arr!([BarbarianAgilityCourse::PIPE.obj(), BarbarianAgilityCourse::BACK_PIPE.obj(), BarbarianAgilityCourse::SWING.obj(), BarbarianAgilityCourse::LOG.obj(), BarbarianAgilityCourse::LEDGE.obj(), BarbarianAgilityCourse::NET.obj(), BarbarianAgilityCourse::HANDHOLDS.obj()]));
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == BarbarianAgilityCourse::BACK_PIPE || obj.get_id() == BarbarianAgilityCourse::PIPE {
                if Functions::get_current_level(player, Skill::AGILITY().get().id().unwrap()) < 35 {
                    player.message(&s("You need an agility level of 35 to attempt to squeeze through the pipe"));
                    return;
                }
                if player.get_fatigue() >= 150000 {
                    player.message(&s("You are too tired to squeeze through the pipe"));
                    return;
                }
                player.message(&s("You squeeze through the pipe"));
                Functions::delay_1(3).await;
                if player.get_y() <= 551 {
                    Functions::boundary_teleport(player, &Point::location(487, 554));
                } else {
                    Functions::boundary_teleport(player, &Point::location(487, 551));
                }
                player.inc_exp(Skill::AGILITY().get().id().unwrap(), 20, true);
                return;
            }
            if player.get_fatigue() >= 150000 && !Functions::in_array_object_objects(&obj.get_id().obj(), &arr!([BarbarianAgilityCourse::LEDGE.obj(), BarbarianAgilityCourse::HANDHOLDS.obj()])) {
                player.message(&s("you are too tired to train"));
                return;
            }
            let pass_obstacle: bool = self.succeed(player);
            match obj.get_id() {
                BarbarianAgilityCourse::SWING => {
                    player.message(&s("You grab the rope and try and swing across"));
                    Functions::delay_1(3).await;
                    if pass_obstacle {
                        player.message(&s("You skillfully swing across the hole"));
                        Functions::delay_1(3).await;
                        Functions::teleport(player, 486, 559);
                        player.inc_exp(Skill::AGILITY().get().id().unwrap(), 80, true);
                        AgilityUtils::completed_obstacle(player, obj.get_id(), &BarbarianAgilityCourse::obstacles().get(), BarbarianAgilityCourse::lastObstacle().get(), 300);
                    } else {
                        player.message(&s("Your hands slip and you fall to the level below"));
                        Functions::delay_1(3).await;
                        Functions::teleport(player, 486, 3389);
                        player.message(&s("You land painfully on the spikes"));
                        Functions::delay_1(3).await;
                        let swing_damage: i32 = Math::round((player.get_skills().get_level(Skill::HITS().get().id().unwrap()) as f64) * 0.15) as i32;
                        player.damage(swing_damage);
                        Functions::say(player, &s("ouch")).await;
                    }
                }
                BarbarianAgilityCourse::LOG => {
                    player.message(&s("you stand on the slippery log"));
                    Functions::delay_1(3).await;
                    if pass_obstacle {
                        Functions::boundary_teleport(player, &Point::location(489, 563));
                        Functions::delay().await;
                        Functions::boundary_teleport(player, &Point::location(490, 563));
                        Functions::delay().await;
                        player.message(&s("and walk across"));
                        Functions::boundary_teleport(player, &Point::location(492, 563));
                        player.inc_exp(Skill::AGILITY().get().id().unwrap(), 50, true);
                        AgilityUtils::completed_obstacle(player, obj.get_id(), &BarbarianAgilityCourse::obstacles().get(), BarbarianAgilityCourse::lastObstacle().get(), 300);
                    } else {
                        let slip_damage: i32 = Math::round((player.get_skills().get_level(Skill::HITS().get().id().unwrap()) as f64) * 0.1) as i32;
                        player.message(&s("Your lose your footing and land in the water"));
                        Functions::teleport(player, 490, 561);
                        player.message(&s("Something in the water bites you"));
                        player.damage(slip_damage);
                    }
                }
                BarbarianAgilityCourse::NET => {
                    player.message(&s("You climb up the netting"));
                    Functions::teleport(player, 496, 1507);
                    player.inc_exp(Skill::AGILITY().get().id().unwrap(), 50, true);
                    AgilityUtils::completed_obstacle(player, obj.get_id(), &BarbarianAgilityCourse::obstacles().get(), BarbarianAgilityCourse::lastObstacle().get(), 300);
                }
                BarbarianAgilityCourse::LEDGE => {
                    if obj.get_x() != 498 {
                        return;
                    }
                    player.message(&s("You put your foot on the ledge and try to edge across"));
                    Functions::delay_1(2).await;
                    if pass_obstacle {
                        Functions::teleport(player, 501, 1506);
                        player.message(&s("You skillfully balance across the hole"));
                        player.inc_exp(Skill::AGILITY().get().id().unwrap(), 80, true);
                        AgilityUtils::completed_obstacle(player, obj.get_id(), &BarbarianAgilityCourse::obstacles().get(), BarbarianAgilityCourse::lastObstacle().get(), 300);
                    } else {
                        let ledge_damage: i32 = Math::round((player.get_skills().get_level(Skill::HITS().get().id().unwrap()) as f64) * 0.15) as i32;
                        player.message(&s("you lose your footing and fall to the level below"));
                        Functions::teleport(player, 499, 563);
                        player.message(&s("You land painfully on the spikes"));
                        player.damage(ledge_damage);
                        Functions::say_3(player, &null(), &arr!([s("ouch")])).await;
                    }
                }
                BarbarianAgilityCourse::HANDHOLDS => {
                    player.message(&s("You climb up the wall"));
                    Functions::teleport(player, 497, 555);
                    player.inc_exp(Skill::AGILITY().get().id().unwrap(), 20, true);
                }
                _ => {}
            }
        })
    }
    pub fn block_op_bound(&self, player: &Player, obj: &GameObject, click: Option<i32>) -> bool {
        return Functions::in_array_object_objects(&obj.get_id().obj(), &arr!([BarbarianAgilityCourse::LOW_WALL.obj(), BarbarianAgilityCourse::LOW_WALL2.obj()]));
    }
    pub fn on_op_bound<'a>(&'a self, player: &'a Player, obj: &'a GameObject, click: Option<i32>) -> Later<'a, ()> {
        Box::pin(async move {
            if player.get_fatigue() >= 150000 {
                player.message(&s("you are too tired to jump the wall"));
                return;
            }
            player.message(&s("You jump over the wall"));
            Functions::delay_1(1).await;
            Functions::boundary_teleport(player, &Point::location(if player.get_x() == obj.get_x() { player.get_x() - 1 } else { player.get_x() + 1 }, player.get_y()));
            player.inc_exp(Skill::AGILITY().get().id().unwrap(), 20, true);
            AgilityUtils::completed_obstacle(player, obj.get_id(), &BarbarianAgilityCourse::obstacles().get(), BarbarianAgilityCourse::lastObstacle().get(), 300);
        })
    }
    pub fn succeed(&self, player: &Player) -> bool {
        return Formulae::calc_production_successful_legacy_5(35, Functions::get_current_level(player, Skill::AGILITY().get().id().unwrap()), false, 50, 4);
    }
}
