// Translated from com.openrsc.server.plugins.authentic.quests.members.legendsquest.obstacles.LegendsQuestCaveAgility by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub LegendsQuestCaveAgility(LegendsQuestCaveAgilityFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.legendsquest.obstacles.LegendsQuestCaveAgility" [OpLocTrigger] {
    }
    methods {
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| LegendsQuestCaveAgility::of(this).block_op_loc(player, obj, command);
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, command| LegendsQuestCaveAgility::of(this).on_op_loc(player, obj, command);
    }
}

impl LegendsQuestCaveAgility {
    pub const ROCK_HEWN_STAIRS_1: i32 = 1114;
    pub const ROCK_HEWN_STAIRS_2: i32 = 1123;
    pub const ROCK_HEWN_STAIRS_3: i32 = 1124;
    pub const ROCK_HEWN_STAIRS_4: i32 = 1125;
    pub const ROCKY_WALKWAY_1: i32 = 558;
    pub const ROCKY_WALKWAY_2: i32 = 559;
    pub const ROCKY_WALKWAY_3: i32 = 560;
    pub const ROCKY_WALKWAY_4: i32 = 561;
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        return Functions::in_array_object_objects(&obj.get_id().obj(), &arr!([LegendsQuestCaveAgility::ROCK_HEWN_STAIRS_1.obj(), LegendsQuestCaveAgility::ROCK_HEWN_STAIRS_2.obj(), LegendsQuestCaveAgility::ROCK_HEWN_STAIRS_3.obj(), LegendsQuestCaveAgility::ROCK_HEWN_STAIRS_4.obj(), LegendsQuestCaveAgility::ROCKY_WALKWAY_1.obj(), LegendsQuestCaveAgility::ROCKY_WALKWAY_2.obj(), LegendsQuestCaveAgility::ROCKY_WALKWAY_3.obj(), LegendsQuestCaveAgility::ROCKY_WALKWAY_4.obj()]));
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            match obj.get_id() {
                LegendsQuestCaveAgility::ROCKY_WALKWAY_1 | LegendsQuestCaveAgility::ROCKY_WALKWAY_2 | LegendsQuestCaveAgility::ROCKY_WALKWAY_3 | LegendsQuestCaveAgility::ROCKY_WALKWAY_4 => {
                    if player.get_x() == obj.get_x() && player.get_y() == obj.get_y() {
                        player.message(&s("You're standing there already!"));
                        return;
                    }
                    if self.succeed(player, 50) {
                        player.message(&s("You manage to keep your balance."));
                        player.teleport(obj.get_x(), obj.get_y());
                        player.inc_exp(Skill::AGILITY().get().id().unwrap(), 20, true);
                    } else {
                        player.teleport(421, 3699);
                        player.message(&s("You slip and fall..."));
                        let fail_scene: i32 = DataConversions::random(0, 10);
                        if fail_scene == 0 {
                            player.message(&s("...but you luckily avoid any damage."));
                        } else if fail_scene <= 2 {
                            player.damage(DataConversions::random(3, 6));
                            player.message(&s("...and take a bit of damage."));
                        } else if fail_scene <= 5 {
                            player.damage(DataConversions::random(7, 11));
                            player.message(&s("...and take some damage."));
                        } else if fail_scene <= 7 {
                            player.damage(DataConversions::random(12, 16));
                            player.message(&s("...and take damage."));
                        } else if fail_scene <= 9 {
                            player.damage(DataConversions::random(17, 23));
                            player.message(&s("...and are injured."));
                        } else {
                            player.damage(DataConversions::random(24, 31));
                            player.message(&s("...and take some major damage."));
                        }
                        player.inc_exp(Skill::AGILITY().get().id().unwrap(), 5, true);
                    }
                }
                LegendsQuestCaveAgility::ROCK_HEWN_STAIRS_4 => {
                    if Functions::get_current_level(player, Skill::AGILITY().get().id().unwrap()) < 50 {
                        player.message(&s("You need an agility level of 50 to step these stairs"));
                        return;
                    }
                    if self.succeed(player, 50) {
                        if player.get_x() <= 419 {
                            player.message(&s("You climb down the steps."));
                            player.teleport(421, 3707);
                            Functions::delay().await;
                            player.inc_exp(Skill::AGILITY().get().id().unwrap(), 20, true);
                            player.teleport(423, 3707);
                        } else {
                            player.message(&s("You climb up the stairs."));
                            player.teleport(421, 3707);
                            Functions::delay().await;
                            player.inc_exp(Skill::AGILITY().get().id().unwrap(), 20, true);
                            player.teleport(419, 3707);
                        }
                    } else {
                        player.message(&s("You slip and fall..."));
                        player.damage(DataConversions::random(2, 3));
                        player.teleport(421, 3707);
                        Functions::delay().await;
                        player.inc_exp(Skill::AGILITY().get().id().unwrap(), 5, true);
                        player.teleport(423, 3707);
                    }
                }
                LegendsQuestCaveAgility::ROCK_HEWN_STAIRS_3 => {
                    if Functions::get_current_level(player, Skill::AGILITY().get().id().unwrap()) < 50 {
                        player.message(&s("You need an agility level of 50 to step these stairs"));
                        return;
                    }
                    if self.succeed(player, 50) {
                        if player.get_y() <= 3702 {
                            player.message(&s("You climb down the steps."));
                            player.teleport(419, 3704);
                            Functions::delay().await;
                            player.inc_exp(Skill::AGILITY().get().id().unwrap(), 20, true);
                            player.teleport(419, 3706);
                        } else {
                            player.message(&s("You climb up the stairs."));
                            player.teleport(419, 3704);
                            Functions::delay().await;
                            player.inc_exp(Skill::AGILITY().get().id().unwrap(), 20, true);
                            player.teleport(419, 3702);
                        }
                    } else {
                        player.message(&s("You slip and fall..."));
                        player.damage(DataConversions::random(2, 3));
                        player.teleport(419, 3704);
                        Functions::delay().await;
                        player.inc_exp(Skill::AGILITY().get().id().unwrap(), 5, true);
                        player.teleport(419, 3706);
                    }
                }
                LegendsQuestCaveAgility::ROCK_HEWN_STAIRS_2 => {
                    if Functions::get_current_level(player, Skill::AGILITY().get().id().unwrap()) < 50 {
                        player.message(&s("You need an agility level of 50 to step these stairs"));
                        return;
                    }
                    if self.succeed(player, 50) {
                        if player.get_x() >= 426 {
                            player.message(&s("You climb down the steps."));
                            player.teleport(424, 3702);
                            Functions::delay().await;
                            player.inc_exp(Skill::AGILITY().get().id().unwrap(), 20, true);
                            player.teleport(422, 3702);
                        } else {
                            player.message(&s("You climb up the stairs."));
                            player.teleport(424, 3702);
                            Functions::delay().await;
                            player.inc_exp(Skill::AGILITY().get().id().unwrap(), 20, true);
                            player.teleport(426, 3702);
                        }
                    } else {
                        player.message(&s("You slip and fall..."));
                        player.damage(DataConversions::random(2, 3));
                        player.teleport(424, 3702);
                        Functions::delay().await;
                        player.inc_exp(Skill::AGILITY().get().id().unwrap(), 5, true);
                        player.teleport(422, 3702);
                    }
                }
                LegendsQuestCaveAgility::ROCK_HEWN_STAIRS_1 => {
                    if Functions::get_current_level(player, Skill::AGILITY().get().id().unwrap()) < 50 {
                        player.message(&s("You need an agility level of 50 to step these stairs"));
                        return;
                    }
                    if self.succeed(player, 50) {
                        if player.get_y() >= 3706 {
                            player.message(&s("You climb down the steps."));
                            player.teleport(426, 3704);
                            Functions::delay().await;
                            player.inc_exp(Skill::AGILITY().get().id().unwrap(), 20, true);
                            player.teleport(426, 3702);
                        } else {
                            player.message(&s("You climb up the stairs."));
                            player.teleport(426, 3704);
                            Functions::delay().await;
                            player.inc_exp(Skill::AGILITY().get().id().unwrap(), 20, true);
                            player.teleport(426, 3706);
                        }
                    } else {
                        player.message(&s("You slip and fall..."));
                        player.damage(DataConversions::random(2, 3));
                        player.teleport(426, 3704);
                        Functions::delay().await;
                        player.inc_exp(Skill::AGILITY().get().id().unwrap(), 5, true);
                        player.teleport(426, 3702);
                    }
                }
                _ => {}
            }
        })
    }
    pub fn succeed(&self, player: &Player, req: i32) -> bool {
        return Formulae::calc_production_successful_legacy(req, Functions::get_current_level(player, Skill::AGILITY().get().id().unwrap()), false, req + 30);
    }
}
