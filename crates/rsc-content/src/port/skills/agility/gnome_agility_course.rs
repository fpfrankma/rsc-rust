// Translated from com.openrsc.server.plugins.authentic.skills.agility.GnomeAgilityCourse by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub GnomeAgilityCourse(GnomeAgilityCourseFields): Obj, "com.openrsc.server.plugins.authentic.skills.agility.GnomeAgilityCourse" [OpLocTrigger] {
    }
    methods {
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| GnomeAgilityCourse::of(this).block_op_loc(player, obj, command);
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, command| GnomeAgilityCourse::of(this).on_op_loc(player, obj, command);
    }
}

impl GnomeAgilityCourse {
    pub const BALANCE_LOG: i32 = 655;
    pub const NET: i32 = 647;
    pub const WATCH_TOWER: i32 = 648;
    pub const ROPE_SWING: i32 = 650;
    pub const LANDING: i32 = 649;
    pub const SECOND_NET: i32 = 653;
    pub const PIPE: i32 = 654;
    #[allow(non_snake_case)]
    pub fn obstacles() -> &'static Field<Set<Option<i32>>> {
        static_field!(Set<Option<i32>> = Set::<Option<i32>>::new_collection(&Arrays::as_list(&arr!([Some(GnomeAgilityCourse::BALANCE_LOG), Some(GnomeAgilityCourse::NET), Some(GnomeAgilityCourse::WATCH_TOWER), Some(GnomeAgilityCourse::ROPE_SWING), Some(GnomeAgilityCourse::LANDING), Some(GnomeAgilityCourse::SECOND_NET)]))))
    }
    #[allow(non_snake_case)]
    pub fn lastObstacle() -> &'static Field<Option<i32>> {
        static_field!(Option<i32> = Some(GnomeAgilityCourse::PIPE))
    }
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        return Functions::in_array_object_objects(&obj.get_id().obj(), &arr!([GnomeAgilityCourse::BALANCE_LOG.obj(), GnomeAgilityCourse::NET.obj(), GnomeAgilityCourse::WATCH_TOWER.obj(), GnomeAgilityCourse::ROPE_SWING.obj(), GnomeAgilityCourse::LANDING.obj(), GnomeAgilityCourse::SECOND_NET.obj(), GnomeAgilityCourse::PIPE.obj()]));
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if player.get_fatigue() >= 150000 && !Functions::in_array_object_objects(&obj.get_id().obj(), &arr!([GnomeAgilityCourse::WATCH_TOWER.obj(), GnomeAgilityCourse::ROPE_SWING.obj(), GnomeAgilityCourse::LANDING.obj()])) {
                player.message(&s("you are too tired to train"));
                return;
            }
            let mut gnome_trainer: Npc = null();
            match obj.get_id() {
                GnomeAgilityCourse::BALANCE_LOG => {
                    player.message(&s("you stand on the slippery log"));
                    Functions::boundary_teleport(player, &Point::location(692, 494));
                    Functions::delay().await;
                    Functions::teleport(player, 692, 495);
                    Functions::delay().await;
                    Functions::boundary_teleport(player, &Point::location(692, 496));
                    Functions::delay().await;
                    Functions::boundary_teleport(player, &Point::location(692, 497));
                    Functions::delay().await;
                    Functions::boundary_teleport(player, &Point::location(692, 498));
                    Functions::delay().await;
                    Functions::boundary_teleport(player, &Point::location(692, 499));
                    Functions::delay().await;
                    player.message(&s("and walk across"));
                    player.inc_exp(Skill::AGILITY().get().id().unwrap(), 30, true);
                    AgilityUtils::completed_obstacle(player, obj.get_id(), &GnomeAgilityCourse::obstacles().get(), GnomeAgilityCourse::lastObstacle().get(), 150);
                    return;
                }
                GnomeAgilityCourse::NET => {
                    gnome_trainer = Functions::ifnearvisnpc(player, NpcId::GNOME_TRAINER_STARTINGNET.id(), 10);
                    if !gnome_trainer.is_null() && !AgilityUtils::has_done_obstacle(player, GnomeAgilityCourse::NET, &GnomeAgilityCourse::obstacles().get()) {
                        Functions::npcsay(player, &gnome_trainer, &arr!([s("move it, move it, move it")])).await;
                    }
                    player.message(&s("you climb the net"));
                    Functions::delay_1(3).await;
                    Functions::teleport(player, 692, 1448);
                    player.message(&s("and pull yourself onto the platform"));
                    player.inc_exp(Skill::AGILITY().get().id().unwrap(), 30, true);
                    AgilityUtils::completed_obstacle(player, obj.get_id(), &GnomeAgilityCourse::obstacles().get(), GnomeAgilityCourse::lastObstacle().get(), 150);
                    return;
                }
                GnomeAgilityCourse::WATCH_TOWER => {
                    gnome_trainer = Functions::ifnearvisnpc(player, NpcId::GNOME_TRAINER_PLATFORM.id(), 10);
                    if !gnome_trainer.is_null() && !AgilityUtils::has_done_obstacle(player, GnomeAgilityCourse::WATCH_TOWER, &GnomeAgilityCourse::obstacles().get()) {
                        Functions::npcsay(player, &gnome_trainer, &arr!([s("that's it, straight up, no messing around")])).await;
                    }
                    player.message(&s("you pull yourself up the tree"));
                    Functions::delay_1(2).await;
                    Functions::teleport(player, 693, 2394);
                    player.message(&s("to the platform above"));
                    player.inc_exp(Skill::AGILITY().get().id().unwrap(), 30, true);
                    AgilityUtils::completed_obstacle(player, obj.get_id(), &GnomeAgilityCourse::obstacles().get(), GnomeAgilityCourse::lastObstacle().get(), 150);
                    return;
                }
                GnomeAgilityCourse::ROPE_SWING => {
                    player.message(&s("you reach out and grab the rope swing"));
                    Functions::delay_1(2).await;
                    player.message(&s("you hold on tight"));
                    Functions::delay_1(4).await;
                    Functions::teleport(player, 685, 2396);
                    player.message(&s("and swing to the oppisite platform"));
                    player.inc_exp(Skill::AGILITY().get().id().unwrap(), 30, true);
                    AgilityUtils::completed_obstacle(player, obj.get_id(), &GnomeAgilityCourse::obstacles().get(), GnomeAgilityCourse::lastObstacle().get(), 150);
                    return;
                }
                GnomeAgilityCourse::LANDING => {
                    player.message(&s("you hang down from the tower"));
                    Functions::delay_1(2).await;
                    Functions::teleport(player, 683, 506);
                    player.message(&s("and drop to the floor"));
                    Functions::say_3(player, &null(), &arr!([s("ooof")])).await;
                    player.inc_exp(Skill::AGILITY().get().id().unwrap(), 30, true);
                    AgilityUtils::completed_obstacle(player, obj.get_id(), &GnomeAgilityCourse::obstacles().get(), GnomeAgilityCourse::lastObstacle().get(), 150);
                    return;
                }
                GnomeAgilityCourse::SECOND_NET => {
                    gnome_trainer = Functions::ifnearvisnpc(player, NpcId::GNOME_TRAINER_ENDINGNET.id(), 10);
                    if !gnome_trainer.is_null() && !AgilityUtils::has_done_obstacle(player, GnomeAgilityCourse::SECOND_NET, &GnomeAgilityCourse::obstacles().get()) {
                        Functions::npcsay(player, &gnome_trainer, &arr!([s("my granny can move faster than you")])).await;
                    }
                    player.message(&s("you take a few steps back"));
                    Functions::delay().await;
                    player.set_location(&Point::location(683, 505));
                    player.message(&s("and run towards the net"));
                    Functions::delay().await;
                    Functions::teleport(player, 683, 501);
                    player.inc_exp(Skill::AGILITY().get().id().unwrap(), 30, true);
                    AgilityUtils::completed_obstacle(player, obj.get_id(), &GnomeAgilityCourse::obstacles().get(), GnomeAgilityCourse::lastObstacle().get(), 150);
                    return;
                }
                GnomeAgilityCourse::PIPE => {
                    Functions::mes(&arr!([s("you squeeze into the pipe")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("and shuffle down into it")]));
                    Functions::delay_1(3).await;
                    Functions::teleport(player, 683, 494);
                    gnome_trainer = Functions::ifnearvisnpc(player, NpcId::GNOME_TRAINER_ENTRANCE.id(), 10);
                    if !gnome_trainer.is_null() && !AgilityUtils::has_done_obstacle(player, GnomeAgilityCourse::PIPE, &GnomeAgilityCourse::obstacles().get()) {
                        Functions::npcsay(player, &gnome_trainer, &arr!([s("that's the way, well done")])).await;
                    }
                    player.inc_exp(Skill::AGILITY().get().id().unwrap(), 30, true);
                    AgilityUtils::completed_obstacle(player, obj.get_id(), &GnomeAgilityCourse::obstacles().get(), GnomeAgilityCourse::lastObstacle().get(), 150);
                    return;
                }
                _ => {}
            }
        })
    }
}
