// Translated from com.openrsc.server.plugins.authentic.skills.agility.AgilityShortcuts by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub AgilityShortcuts(AgilityShortcutsFields): Obj, "com.openrsc.server.plugins.authentic.skills.agility.AgilityShortcuts" [OpLocTrigger, UseLocTrigger] {
    }
    methods {
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| AgilityShortcuts::of(this).block_op_loc(player, obj, command);
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, command| AgilityShortcuts::of(this).on_op_loc(player, obj, command);
        USE_LOC_TRIGGER_BLOCK_USE_LOC: fn(&Obj, &Player, &GameObject, &Item) -> bool = |this, player, obj, item| AgilityShortcuts::of(this).block_use_loc(player, obj, item);
        USE_LOC_TRIGGER_ON_USE_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Item) -> Later<'b, ()> = |this, player, obj, item| AgilityShortcuts::of(this).on_use_loc(player, obj, item);
    }
}

impl AgilityShortcuts {
    pub const SHORTCUT_FALADOR_HANDHOLD: i32 = 693;
    pub const SHORTCUT_BRIMHAVEN_SWING: i32 = 694;
    pub const SHORTCUT_BRIMHAVEN_BACK_SWING: i32 = 695;
    pub const SHORTCUT_EDGE_DUNGEON_SWING: i32 = 684;
    pub const SHORTCUT_EDGE_DUNGEON_BACK_SWING: i32 = 685;
    pub const SHORTCUT_WEST_COALTRUCKS_LOG: i32 = 681;
    pub const SHORTCUT_EAST_COALTRUCKS_LOG: i32 = 680;
    pub const SHILO_VILLAGE_ROCKS_TO_BRIDGE: i32 = 710;
    pub const SHILO_VILLAGE_BRIDGE_BLOCKADE_JUMP: i32 = 691;
    pub const SHORTCUT_YANILLE_AGILITY_ROPESWING: i32 = 628;
    pub const SHORTCUT_YANILLE_AGILITY_ROPESWING_BACK: i32 = 627;
    pub const SHORTCUT_YANILLE_AGILITY_LEDGE: i32 = 614;
    pub const SHORTCUT_YANILLE_AGILITY_LEDGE_BACK: i32 = 615;
    pub const SHORTCUT_YANILLE_PILE_OF_RUBBLE: i32 = 636;
    pub const SHORTCUT_YANILLE_PILE_OF_RUBBLE_UP: i32 = 633;
    pub const SHORTCUT_YANILLE_PIPE: i32 = 656;
    pub const SHORTCUT_YANILLE_PIPE_BACK: i32 = 657;
    pub const GREW_ISLAND_ROPE_ATTACH: i32 = 662;
    pub const GREW_ISLAND_ROPE_ATTACHED: i32 = 663;
    pub const GREW_ISLAND_SWING_BACK: i32 = 664;
    pub const EAST_KARAMJA_LOG: i32 = 692;
    pub const EAST_KARAMJA_STONES: i32 = 701;
    pub const YANILLE_CLIMBING_ROCKS: i32 = 1029;
    pub const YANILLE_WATCHTOWER_HANDHOLDS: i32 = 658;
    pub const TAVERLY_PIPE: i32 = 1236;
    pub const TAVERLY_PIPE_RETURN: i32 = 1237;
    pub const ENTRANA_RUBBLE: i32 = 1286;
    pub const TAVERLY_STEPPING_STONE: i32 = 1287;
    pub const CATHERBY_STEPPING_STONE: i32 = 1288;
    pub const FALADOR_MEMBERS_EXIT_HANDHOLDS: i32 = 1290;
    pub const KBD_TO_LAVADUNG_STEPPING_STONE: i32 = 1291;
    pub const LAVADUNG_TO_KBD_STEPPING_STONE: i32 = 1292;
    pub const SHILO_TO_NATURE_STEPPING_STONE: i32 = 1295;
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        return Functions::in_array_object_objects(&obj.get_id().obj(), &arr!([AgilityShortcuts::SHORTCUT_YANILLE_PIPE.obj(), AgilityShortcuts::SHORTCUT_YANILLE_PIPE_BACK.obj(), AgilityShortcuts::SHORTCUT_YANILLE_PILE_OF_RUBBLE.obj(), AgilityShortcuts::SHORTCUT_YANILLE_PILE_OF_RUBBLE_UP.obj(), AgilityShortcuts::SHORTCUT_YANILLE_AGILITY_LEDGE.obj(), AgilityShortcuts::SHORTCUT_YANILLE_AGILITY_LEDGE_BACK.obj(), AgilityShortcuts::SHORTCUT_FALADOR_HANDHOLD.obj(), AgilityShortcuts::SHORTCUT_BRIMHAVEN_SWING.obj(), AgilityShortcuts::SHORTCUT_BRIMHAVEN_BACK_SWING.obj(), AgilityShortcuts::SHORTCUT_EDGE_DUNGEON_SWING.obj(), AgilityShortcuts::SHORTCUT_EDGE_DUNGEON_BACK_SWING.obj(), AgilityShortcuts::SHORTCUT_WEST_COALTRUCKS_LOG.obj(), AgilityShortcuts::SHORTCUT_EAST_COALTRUCKS_LOG.obj(), AgilityShortcuts::SHORTCUT_YANILLE_AGILITY_ROPESWING.obj(), AgilityShortcuts::SHORTCUT_YANILLE_AGILITY_ROPESWING_BACK.obj(), AgilityShortcuts::GREW_ISLAND_ROPE_ATTACHED.obj(), AgilityShortcuts::GREW_ISLAND_SWING_BACK.obj(), AgilityShortcuts::EAST_KARAMJA_LOG.obj(), AgilityShortcuts::EAST_KARAMJA_STONES.obj(), AgilityShortcuts::YANILLE_CLIMBING_ROCKS.obj(), AgilityShortcuts::YANILLE_WATCHTOWER_HANDHOLDS.obj(), AgilityShortcuts::SHILO_VILLAGE_ROCKS_TO_BRIDGE.obj(), AgilityShortcuts::SHILO_VILLAGE_BRIDGE_BLOCKADE_JUMP.obj(), AgilityShortcuts::TAVERLY_PIPE.obj(), AgilityShortcuts::TAVERLY_PIPE_RETURN.obj(), AgilityShortcuts::ENTRANA_RUBBLE.obj(), AgilityShortcuts::TAVERLY_STEPPING_STONE.obj(), AgilityShortcuts::CATHERBY_STEPPING_STONE.obj(), AgilityShortcuts::FALADOR_MEMBERS_EXIT_HANDHOLDS.obj(), AgilityShortcuts::KBD_TO_LAVADUNG_STEPPING_STONE.obj(), AgilityShortcuts::LAVADUNG_TO_KBD_STEPPING_STONE.obj(), AgilityShortcuts::SHILO_TO_NATURE_STEPPING_STONE.obj()]));
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            let mut success: i32 = 0;
            let mut damage: i32 = 0;
            match obj.get_id() {
                AgilityShortcuts::SHILO_VILLAGE_BRIDGE_BLOCKADE_JUMP => {
                    if Functions::get_current_level(player, Skill::AGILITY().get().id().unwrap()) < 32 {
                        player.message(&s("You need an agility level of 32 to climb the rocks"));
                        return;
                    }
                    Functions::mes(&arr!([s("The bridge beyond this fence looks very unsafe.")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("However, you could try to negotiate it if you're feeling very agile.")]));
                    Functions::delay_1(3).await;
                    player.message(&s("Would you like to try?"));
                    let jump_menu: i32 = Functions::multi(player, &arr!([s("No thanks! It looks far too dangerous!"), s("Yes, I'm totally brave and quite agile!")])).await;
                    if jump_menu == 0 {
                        Functions::mes(&arr!([s("You decide that common sense is the better part of valour.")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("And stop yourself from being hurled to what must be an ")]));
                        Functions::delay_1(3).await;
                        player.message(&s("inevitable death."));
                    } else if jump_menu == 1 {
                        Functions::mes(&arr!([s("You prepare to negotiate the bridge fence...")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("You run and jump...")]));
                        Functions::delay_1(3).await;
                        if self.succeed(player, 32) {
                            player.message(&s("...and land perfectly on the other side!"));
                            if player.get_x() >= 460 {
                                player.teleport(458, 828);
                            } else {
                                player.teleport(460, 828);
                            }
                        } else {
                            player.message(&s("...slip and fall incompetently into the river below!"));
                            player.teleport(458, 832);
                            Functions::say_3(player, &null(), &arr!([s("* Ahhhhhhhhhh! *")])).await;
                            player.damage(Functions::get_current_level(player, Skill::HITS().get().id().unwrap()) / 10);
                            Functions::delay().await;
                            player.teleport(458, 836);
                            player.damage(Functions::get_current_level(player, Skill::HITS().get().id().unwrap()) / 10);
                            Functions::delay_1(2).await;
                            Functions::say_3(player, &null(), &arr!([s("* Gulp! *")])).await;
                            Functions::delay_1(3).await;
                            player.teleport(459, 841);
                            Functions::say_3(player, &null(), &arr!([s("* Gulp! *")])).await;
                            Functions::delay_1(2).await;
                            player.message(&s("You just manage to drag your pitiful frame onto the river bank."));
                            Functions::say_3(player, &null(), &arr!([s("* Gasp! *")])).await;
                            player.damage(Functions::get_current_level(player, Skill::HITS().get().id().unwrap()) / 10);
                            Functions::delay_1(2).await;
                            player.message(&s("Though you nearly drowned in the river!"));
                        }
                    }
                }
                AgilityShortcuts::SHILO_VILLAGE_ROCKS_TO_BRIDGE => {
                    if Functions::get_current_level(player, Skill::AGILITY().get().id().unwrap()) < 32 {
                        player.message(&s("You need an agility level of 32 to climb the rocks"));
                        return;
                    }
                    Functions::mes(&arr!([s("These rocks look quite dangerous to climb.")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("But you may be able to scale them.")]));
                    Functions::delay_1(3).await;
                    player.message(&s("Would you like to try?"));
                    let menu: i32 = Functions::multi(player, &arr!([s("Yes, I can easily climb this!"), s("Nope, I'm sure I'll probably fall!")])).await;
                    if menu == 0 {
                        if self.succeed(player, 32) {
                            Functions::mes(&arr!([s("You manage to climb the rocks succesfully and pick")]));
                            Functions::delay_1(3).await;
                            if obj.get_x() == 450 {
                                player.message(&s("a route though the trecherous embankment to the top."));
                                player.teleport(452, 829);
                            } else {
                                player.message(&s("a route though the trecherous embankment to the bottom."));
                                player.teleport(449, 828);
                            }
                        } else {
                            player.teleport(450, 828);
                            Functions::mes(&arr!([s("You fall and hurt yourself.")]));
                            Functions::delay_1(3).await;
                            player.damage(Functions::get_current_level(player, Skill::HITS().get().id().unwrap()) / 10);
                            Functions::delay().await;
                            player.teleport(449, 828);
                        }
                    } else if menu == 1 {
                        player.message(&s("You decide not to climb the rocks."));
                    }
                }
                AgilityShortcuts::SHORTCUT_FALADOR_HANDHOLD => {
                    if Functions::get_current_level(player, Skill::AGILITY().get().id().unwrap()) < 5 {
                        player.message(&s("You need an agility level of 5 to climb the wall"));
                        return;
                    }
                    player.message(&s("You climb over the wall"));
                    Functions::teleport(player, 338, 555);
                    player.inc_exp(Skill::AGILITY().get().id().unwrap(), 50, true);
                }
                AgilityShortcuts::SHORTCUT_BRIMHAVEN_SWING => {
                    if Functions::get_current_level(player, Skill::AGILITY().get().id().unwrap()) < 10 {
                        player.message(&s("You need an agility level of 10 to attempt to swing on this vine"));
                        return;
                    }
                    player.message(&s("You grab the vine and try and swing across"));
                    Functions::delay_1(2).await;
                    Functions::teleport(player, 511, 669);
                    player.message(&s("You skillfully swing across the stream"));
                    Functions::say_3(player, &null(), &arr!([s("Aaaaahahah")])).await;
                    player.inc_exp(Skill::AGILITY().get().id().unwrap(), 20, true);
                }
                AgilityShortcuts::SHORTCUT_BRIMHAVEN_BACK_SWING => {
                    if Functions::get_current_level(player, Skill::AGILITY().get().id().unwrap()) < 10 {
                        player.message(&s("You need an agility level of 10 to attempt to swing on this vine"));
                        return;
                    }
                    player.message(&s("You grab the vine and try and swing across"));
                    Functions::delay_1(2).await;
                    Functions::teleport(player, 508, 668);
                    player.message(&s("You skillfully swing across the stream"));
                    Functions::say_3(player, &null(), &arr!([s("Aaaaahahah")])).await;
                    player.inc_exp(Skill::AGILITY().get().id().unwrap(), 20, true);
                }
                AgilityShortcuts::SHORTCUT_EDGE_DUNGEON_SWING => {
                    if Functions::get_current_level(player, Skill::AGILITY().get().id().unwrap()) < 15 {
                        player.message(&s("You need an agility level of 15 to attempt to swing on this rope"));
                        return;
                    }
                    Functions::delay_1(2).await;
                    Functions::teleport(player, 207, 3221);
                    player.message(&s("You skillfully swing across the hole"));
                    player.inc_exp(Skill::AGILITY().get().id().unwrap(), 40, true);
                }
                AgilityShortcuts::SHORTCUT_EDGE_DUNGEON_BACK_SWING => {
                    if Functions::get_current_level(player, Skill::AGILITY().get().id().unwrap()) < 15 {
                        player.message(&s("You need an agility level of 15 to attempt to swing on this rope"));
                        return;
                    }
                    Functions::delay_1(2).await;
                    Functions::teleport(player, 206, 3225);
                    player.message(&s("You skillfully swing across the hole"));
                    player.inc_exp(Skill::AGILITY().get().id().unwrap(), 40, true);
                }
                AgilityShortcuts::SHORTCUT_WEST_COALTRUCKS_LOG => {
                    if Functions::get_current_level(player, Skill::AGILITY().get().id().unwrap()) < 20 {
                        player.message(&s("You need an agility level of 20 to attempt balancing along this log"));
                        return;
                    }
                    player.message(&s("You stand on the slippery log"));
                    {
                        let mut x: i32 = 595;
                        while x >= 592 {
                            Functions::teleport(player, x, 458);
                            Functions::delay().await;
                            x -= 1;
                        }
                    }
                    player.message(&s("and you walk across"));
                    player.inc_exp(Skill::AGILITY().get().id().unwrap(), 34, true);
                }
                AgilityShortcuts::SHORTCUT_EAST_COALTRUCKS_LOG => {
                    if Functions::get_current_level(player, Skill::AGILITY().get().id().unwrap()) < 20 {
                        player.message(&s("You need an agility level of 20 to attempt balancing along this log"));
                        return;
                    }
                    player.message(&s("You stand on the slippery log"));
                    for x in 595..=598 {
                        Functions::teleport(player, x, 458);
                        Functions::delay().await;
                    }
                    player.message(&s("and you walk across"));
                    player.inc_exp(Skill::AGILITY().get().id().unwrap(), 34, true);
                }
                AgilityShortcuts::SHORTCUT_YANILLE_AGILITY_ROPESWING => {
                    if Functions::get_current_level(player, Skill::AGILITY().get().id().unwrap()) < 57 {
                        player.message(&s("You need an agility level of 57 to attempt to swing on this rope"));
                        return;
                    }
                    if player.get_fatigue() >= 150000 {
                        player.message(&s("You are too tired to swing on the rope"));
                        return;
                    }
                    player.message(&s("You grab the rope and try and swing across"));
                    Functions::delay_1(2).await;
                    if !self.succeed_3(player, 57, 77) {
                        Functions::mes(&arr!([s("You miss the opposite side and fall to the level below")]));
                        Functions::teleport(player, 596, 3534);
                        return;
                    }
                    Functions::teleport(player, 596, 3581);
                    player.message(&s("You skillfully swing across the hole"));
                    player.inc_exp(Skill::AGILITY().get().id().unwrap(), 110, true);
                }
                AgilityShortcuts::SHORTCUT_YANILLE_AGILITY_ROPESWING_BACK => {
                    if Functions::get_current_level(player, Skill::AGILITY().get().id().unwrap()) < 57 {
                        player.message(&s("You need an agility level of 57 to attempt to swing on this rope"));
                        return;
                    }
                    if player.get_fatigue() >= 150000 {
                        player.message(&s("You are too tired to swing on the rope"));
                        return;
                    }
                    player.message(&s("You grab the rope and try and swing across"));
                    Functions::delay_1(2).await;
                    if !self.succeed_3(player, 57, 77) {
                        Functions::mes(&arr!([s("You miss the opposite side and fall to the level below")]));
                        Functions::teleport(player, 598, 3536);
                        return;
                    }
                    Functions::teleport(player, 598, 3585);
                    player.message(&s("You skillfully swing across the hole"));
                    player.inc_exp(Skill::AGILITY().get().id().unwrap(), 110, true);
                }
                AgilityShortcuts::SHORTCUT_YANILLE_AGILITY_LEDGE => {
                    if Functions::get_current_level(player, Skill::AGILITY().get().id().unwrap()) < 40 {
                        player.message(&s("You need an agility level of 40 to attempt balancing along this log"));
                        return;
                    }
                    if player.get_fatigue() >= 150000 {
                        player.message(&s("You are too tired to balance on the ledge"));
                        return;
                    }
                    player.message(&s("You put your foot on the ledge and try to edge across"));
                    Functions::delay_1(3).await;
                    if !self.succeed_3(player, 40, 65) {
                        Functions::mes(&arr!([s("you lose your footing and fall to the level below")]));
                        Functions::teleport(player, 603, 3520);
                        player.damage(((Functions::get_current_level(player, Skill::HITS().get().id().unwrap()) as f64) * 0.2) as i32);
                        return;
                    }
                    Functions::teleport(player, 601, 3563);
                    player.message(&s("You skillfully balance across the hole"));
                    player.inc_exp(Skill::AGILITY().get().id().unwrap(), 90, true);
                }
                AgilityShortcuts::SHORTCUT_YANILLE_AGILITY_LEDGE_BACK => {
                    if Functions::get_current_level(player, Skill::AGILITY().get().id().unwrap()) < 40 {
                        player.message(&s("You need an agility level of 40 to attempt balancing along this log"));
                        return;
                    }
                    if player.get_fatigue() >= 150000 {
                        player.message(&s("You are too tired to balance on the ledge"));
                        return;
                    }
                    player.message(&s("You put your foot on the ledge and try to edge across"));
                    Functions::delay_1(3).await;
                    if !self.succeed_3(player, 40, 65) {
                        Functions::mes(&arr!([s("you lose your footing and fall to the level below")]));
                        Functions::teleport(player, 603, 3520);
                        player.damage(((Functions::get_current_level(player, Skill::HITS().get().id().unwrap()) as f64) * 0.2) as i32);
                        return;
                    }
                    Functions::teleport(player, 601, 3557);
                    player.message(&s("You skillfully balance across the hole"));
                    player.inc_exp(Skill::AGILITY().get().id().unwrap(), 90, true);
                }
                AgilityShortcuts::SHORTCUT_YANILLE_PILE_OF_RUBBLE => {
                    if Functions::get_current_level(player, Skill::AGILITY().get().id().unwrap()) < 67 {
                        player.message(&s("You need an agility level of 67 to attempt to climb down the rubble"));
                        return;
                    }
                    Functions::teleport(player, 580, 3525);
                    player.message(&s("You climb down the pile of rubble"));
                }
                AgilityShortcuts::SHORTCUT_YANILLE_PILE_OF_RUBBLE_UP => {
                    if Functions::get_current_level(player, Skill::AGILITY().get().id().unwrap()) < 67 {
                        player.message(&s("You need an agility level of 67 to attempt to climb up the rubble"));
                        return;
                    }
                    if player.get_fatigue() >= 150000 {
                        player.message(&s("You are too tired to climb up the rubble"));
                        return;
                    }
                    Functions::teleport(player, 582, 3573);
                    player.message(&s("You climb up the pile of rubble"));
                    player.inc_exp(Skill::AGILITY().get().id().unwrap(), 54, true);
                }
                AgilityShortcuts::SHORTCUT_YANILLE_PIPE => {
                    if Functions::get_current_level(player, Skill::AGILITY().get().id().unwrap()) < 49 {
                        player.message(&s("You need an agility level of 49 to attempt to squeeze through the pipe"));
                        return;
                    }
                    if player.get_fatigue() >= 150000 {
                        player.message(&s("You are too tired to squeeze through the pipe"));
                        return;
                    }
                    player.message(&s("You squeeze through the pipe"));
                    Functions::delay_1(2).await;
                    Functions::teleport(player, 608, 3568);
                    player.inc_exp(Skill::AGILITY().get().id().unwrap(), 30, true);
                }
                AgilityShortcuts::SHORTCUT_YANILLE_PIPE_BACK => {
                    if Functions::get_current_level(player, Skill::AGILITY().get().id().unwrap()) < 49 {
                        player.message(&s("You need an agility level of 49 to attempt to squeeze through the pipe"));
                        return;
                    }
                    if player.get_fatigue() >= 150000 {
                        player.message(&s("You are too tired to squeeze through the pipe"));
                        return;
                    }
                    player.message(&s("You squeeze through the pipe"));
                    Functions::delay_1(2).await;
                    Functions::teleport(player, 605, 3568);
                    player.inc_exp(Skill::AGILITY().get().id().unwrap(), 30, true);
                }
                AgilityShortcuts::GREW_ISLAND_ROPE_ATTACHED => {
                    if player.get_x() == 664 && player.get_y() == 755 {
                        player.message(&s("You can't reach the tree from here"));
                        return;
                    }
                    if player.get_fatigue() >= 150000 {
                        player.message(&s("You are too tired to swing on the rope"));
                        return;
                    }
                    if Functions::get_current_level(player, Skill::AGILITY().get().id().unwrap()) < 30 {
                        player.message(&s("You need an agility level of 30 to attempt to swing across the stream"));
                        return;
                    }
                    player.message(&s("You grab the rope and try and swing across"));
                    Functions::delay_1(2).await;
                    Functions::teleport(player, 664, 755);
                    player.message(&s("You skillfully swing across the stream"));
                    player.inc_exp(Skill::AGILITY().get().id().unwrap(), 50, true);
                }
                AgilityShortcuts::GREW_ISLAND_SWING_BACK => {
                    player.message(&s("You grab the rope and try and swing across"));
                    Functions::delay_1(2).await;
                    Functions::teleport(player, 666, 755);
                    player.message(&s("You skillfully swing across the stream"));
                    player.inc_exp(Skill::AGILITY().get().id().unwrap(), 50, true);
                }
                AgilityShortcuts::EAST_KARAMJA_LOG => {
                    if Functions::get_current_level(player, Skill::AGILITY().get().id().unwrap()) < 32 {
                        player.message(&s("You need an agility level of 32 to attempt balancing along this log"));
                        return;
                    }
                    player.message(&s("You attempt to walk over the the slippery log.."));
                    Functions::delay_1(3).await;
                    if !self.succeed(player, 32) {
                        Functions::teleport(player, 368, 781);
                        Functions::delay().await;
                        player.message(&s("@red@You fall into the stream!"));
                        player.message(&s("You lose some health"));
                        Functions::teleport(player, 370, 776);
                        player.damage(1);
                        return;
                    }
                    if player.get_x() <= 367 {
                        Functions::teleport(player, 368, 781);
                        Functions::delay().await;
                        Functions::teleport(player, 370, 781);
                    } else {
                        Functions::teleport(player, 368, 781);
                        Functions::delay().await;
                        Functions::teleport(player, 366, 781);
                    }
                    player.message(&s("...and make it without any problems!"));
                    player.inc_exp(Skill::AGILITY().get().id().unwrap(), 10, true);
                }
                AgilityShortcuts::EAST_KARAMJA_STONES => {
                    if Functions::get_current_level(player, Skill::AGILITY().get().id().unwrap()) < 32 {
                        player.message(&s("You need an agility level of 32 to step on these stones"));
                        return;
                    }
                    if player.get_fatigue() >= 150000 {
                        player.message(&s("You are too fatigued to continue."));
                        return;
                    }
                    player.message(&s("You jump onto the rock"));
                    if player.get_y() <= 805 {
                        Functions::teleport(player, 347, 806);
                        Functions::delay().await;
                        if !self.succeed(player, 32) {
                            Functions::delay_1(2).await;
                            Functions::teleport(player, 341, 809);
                            player.message(&s("@red@!!! You Fall !!!"));
                            Functions::mes(&arr!([s("You get washed up on the other side of the river...")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("After being nearly half drowned")]));
                            Functions::delay_1(3).await;
                            player.damage(player.get_skills().get_level(Skill::HITS().get().id().unwrap()) / 4 + 2);
                            return;
                        }
                        Functions::teleport(player, 346, 808);
                    } else {
                        Functions::teleport(player, 346, 807);
                        Functions::delay().await;
                        if !self.succeed(player, 32) {
                            Functions::delay_1(2).await;
                            Functions::teleport(player, 341, 805);
                            player.message(&s("@red@!!! You Fall !!!"));
                            Functions::mes(&arr!([s("You get washed up on the other side of the river...")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("After being nearly half drowned")]));
                            Functions::delay_1(3).await;
                            player.damage(player.get_skills().get_level(Skill::HITS().get().id().unwrap()) / 4 + 2);
                            return;
                        }
                        Functions::teleport(player, 347, 805);
                    }
                    player.message(&s("And cross the water without problems."));
                    player.inc_exp(Skill::AGILITY().get().id().unwrap(), 10, true);
                }
                AgilityShortcuts::YANILLE_CLIMBING_ROCKS => {
                    if player.get_fatigue() >= 150000 {
                        player.message(&s("You are too tired to climb up the wall"));
                        return;
                    }
                    if Functions::get_current_level(player, Skill::AGILITY().get().id().unwrap()) < 15 {
                        player.message(&s("You need an agility level of 15 to climb the wall"));
                        return;
                    }
                    player.message(&s("You climb over the wall"));
                    Functions::teleport(player, 624, 741);
                    player.inc_exp(Skill::AGILITY().get().id().unwrap(), 40, true);
                }
                AgilityShortcuts::YANILLE_WATCHTOWER_HANDHOLDS => {
                    if player.get_fatigue() >= 150000 {
                        player.message(&s("You are too tired to climb up the wall"));
                        return;
                    }
                    if Functions::get_current_level(player, Skill::AGILITY().get().id().unwrap()) < 18 {
                        player.message(&s("You need an agility level of 18 to climb the wall"));
                        return;
                    }
                    player.message(&s("You climb up the wall"));
                    player.teleport(637, 1680);
                    player.message(&s("And climb in through the window"));
                    player.inc_exp(Skill::AGILITY().get().id().unwrap(), 50, true);
                }
                AgilityShortcuts::TAVERLY_PIPE_RETURN => {
                    if Functions::get_current_level(player, Skill::AGILITY().get().id().unwrap()) < 70 {
                        player.message(&s("You need an agility level of 70 to attempt to squeeze through the pipe"));
                        return;
                    }
                    if player.get_fatigue() >= 150000 {
                        player.message(&s("You are too tired to squeeze through the pipe"));
                        return;
                    }
                    player.message(&s("You squeeze through the pipe"));
                    Functions::teleport(player, 372, 3352);
                    player.inc_exp(Skill::AGILITY().get().id().unwrap(), 30, true);
                }
                AgilityShortcuts::TAVERLY_PIPE => {
                    if Functions::get_current_level(player, Skill::AGILITY().get().id().unwrap()) < 70 {
                        player.message(&s("You need an agility level of 70 to attempt to squeeze through the pipe"));
                        return;
                    }
                    if player.get_fatigue() >= 150000 {
                        player.message(&s("You are too tired to squeeze through the pipe"));
                        return;
                    }
                    player.message(&s("You squeeze through the pipe"));
                    Functions::teleport(player, 375, 3352);
                    player.inc_exp(Skill::AGILITY().get().id().unwrap(), 30, true);
                }
                AgilityShortcuts::ENTRANA_RUBBLE => {
                    if Functions::get_current_level(player, Skill::AGILITY().get().id().unwrap()) < 55 {
                        player.message(&s("You need an agility level of 55 to climb the rubble"));
                        return;
                    }
                    if player.get_fatigue() >= 150000 {
                        player.message(&s("You are too tired to climb the rubble"));
                        return;
                    }
                    Functions::delay().await;
                    if player.get_location().get_y() < 550 {
                        Functions::teleport(player, 434, 551);
                        player.inc_exp(Skill::AGILITY().get().id().unwrap(), 15, true);
                    } else {
                        Functions::teleport(player, 434, 549);
                        player.inc_exp(Skill::AGILITY().get().id().unwrap(), 15, true);
                    }
                }
                AgilityShortcuts::TAVERLY_STEPPING_STONE => {
                    if Functions::get_current_level(player, Skill::AGILITY().get().id().unwrap()) < 50 {
                        player.message(&s("You need an agility level of 50 to use this shortcut"));
                        return;
                    }
                    if player.get_fatigue() >= 150000 {
                        player.message(&s("You are too tired to jump to the stone"));
                        return;
                    }
                    player.teleport(395, 502);
                    Functions::delay_1(1).await;
                    player.face_2(397, 502);
                    player.message(&s("You sure your footing..."));
                    Functions::delay_1(3).await;
                    Functions::teleport(player, 396, 502);
                    player.message(&s("and attempt to cross the stones..."));
                    Functions::delay_1(4).await;
                    success = DataConversions::random(1, 100);
                    if success > 10 || self.wearing_skillcape(player) {
                        Functions::teleport(player, 397, 502);
                        player.message(&s("you make it to the shore of Catherby"));
                        player.inc_exp(Skill::AGILITY().get().id().unwrap(), 60, true);
                    } else {
                        player.message(&s("and fall into the water!"));
                        damage = Functions::get_max_level(player, Skill::HITS().get().id().unwrap()) / 5;
                        if damage >= Functions::get_current_level(player, Skill::HITS().get().id().unwrap()) {
                            player.teleport(394, 502);
                        } else {
                            player.teleport(388, 522);
                        }
                        player.damage(damage);
                    }
                }
                AgilityShortcuts::CATHERBY_STEPPING_STONE => {
                    if Functions::get_current_level(player, Skill::AGILITY().get().id().unwrap()) < 50 {
                        player.message(&s("You need an agility level of 50 to use this shortcut"));
                        return;
                    }
                    if player.get_fatigue() >= 150000 {
                        player.message(&s("You are too tired to jump to the stone"));
                        return;
                    }
                    player.teleport(397, 502);
                    Functions::delay_1(1).await;
                    player.face_2(395, 502);
                    player.message(&s("You sure your footing..."));
                    Functions::delay_1(3).await;
                    Functions::teleport(player, 396, 502);
                    player.message(&s("and attempt to cross the stones..."));
                    Functions::delay_1(4).await;
                    success = DataConversions::random(1, 100);
                    if success > 10 || self.wearing_skillcape(player) {
                        Functions::teleport(player, 395, 502);
                        player.message(&s("you make it to the shore of Taverly"));
                        player.inc_exp(Skill::AGILITY().get().id().unwrap(), 60, true);
                    } else {
                        player.message(&s("and fall into the water!"));
                        damage = Functions::get_max_level(player, Skill::HITS().get().id().unwrap()) / 5;
                        if damage >= Functions::get_current_level(player, Skill::HITS().get().id().unwrap()) {
                            player.teleport(397, 501);
                        } else {
                            player.teleport(388, 522);
                        }
                        player.damage(damage);
                    }
                }
                AgilityShortcuts::FALADOR_MEMBERS_EXIT_HANDHOLDS => {
                    if Functions::get_current_level(player, Skill::AGILITY().get().id().unwrap()) < 40 {
                        player.message(&s("You need an agility level of 40 to climb the wall"));
                        return;
                    }
                    player.message(&s("You climb over the wall"));
                    Functions::teleport(player, 339, 544);
                    player.inc_exp(Skill::AGILITY().get().id().unwrap(), 80, true);
                }
                AgilityShortcuts::KBD_TO_LAVADUNG_STEPPING_STONE => {
                    if Functions::get_current_level(player, Skill::AGILITY().get().id().unwrap()) < 67 {
                        player.message(&s("You need an agility level of 67 to jump to the stone"));
                        return;
                    }
                    if player.get_fatigue() >= 150000 {
                        player.message(&s("You are too tired to jump to the stone"));
                        return;
                    }
                    player.teleport(280, 3015);
                    player.face_2(274, 3015);
                    player.message(&s("You focus on not slipping..."));
                    Functions::delay_1(4).await;
                    if Formulae::calc_production_successful_legacy_5(19, Functions::get_current_level(player, Skill::AGILITY().get().id().unwrap()) - 48, false, 58, 26) || self.wearing_skillcape(player) {
                        player.teleport(278, 3015);
                        Functions::delay_1(3).await;
                        player.teleport(276, 3015);
                        Functions::delay_1(3).await;
                        player.teleport(274, 3015);
                        Functions::delay_1(3).await;
                        player.teleport(272, 3015);
                        player.face_2(272, 3013);
                        Functions::delay_1(3).await;
                        player.teleport(272, 3012);
                        player.message(&s("and skillfully cross the lava"));
                        player.inc_exp(Skill::AGILITY().get().id().unwrap(), 160, true);
                    } else {
                        player.message(&s("but fall into the lava"));
                        let lava_damage: i32 = Math::round((player.get_skills().get_level(Skill::HITS().get().id().unwrap()) as f64) * 0.21) as i32;
                        player.teleport(281, 3016);
                        player.damage(lava_damage);
                    }
                }
                AgilityShortcuts::LAVADUNG_TO_KBD_STEPPING_STONE => {
                    if Functions::get_current_level(player, Skill::AGILITY().get().id().unwrap()) < 67 {
                        player.message(&s("You need an agility level of 67 to jump to the stone"));
                        return;
                    }
                    if player.get_fatigue() >= 150000 {
                        player.message(&s("You are too tired to jump to the stone"));
                        return;
                    }
                    player.teleport(272, 3013);
                    player.face_2(272, 3015);
                    player.message(&s("You focus on not slipping..."));
                    Functions::delay_1(4).await;
                    if Formulae::calc_production_successful_legacy_5(19, Functions::get_current_level(player, Skill::AGILITY().get().id().unwrap()) - 48, false, 58, 26) || self.wearing_skillcape(player) {
                        player.teleport(272, 3015);
                        player.face_2(280, 3015);
                        Functions::delay_1(3).await;
                        player.teleport(274, 3015);
                        Functions::delay_1(3).await;
                        player.teleport(276, 3015);
                        Functions::delay_1(3).await;
                        player.teleport(278, 3015);
                        Functions::delay_1(3).await;
                        player.teleport(281, 3015);
                        player.message(&s("and skillfully cross the lava"));
                        player.inc_exp(Skill::AGILITY().get().id().unwrap(), 160, true);
                    } else {
                        player.message(&s("but fall into the lava"));
                        let lava_damage: i32 = Math::round((player.get_skills().get_level(Skill::HITS().get().id().unwrap()) as f64) * 0.21) as i32;
                        player.teleport(271, 3012);
                        player.damage(lava_damage);
                    }
                }
                AgilityShortcuts::SHILO_TO_NATURE_STEPPING_STONE => {
                    if Functions::get_current_level(player, Skill::AGILITY().get().id().unwrap()) < 85 {
                        player.message(&s("You need an agility level of 85 to jump to the stone"));
                        return;
                    }
                    if player.get_fatigue() >= 150000 {
                        player.message(&s("You are too tired to jump to the stone"));
                        return;
                    }
                    let cross: bool = self.succeed(player, 85);
                    damage = Math::round((player.get_skills().get_level(Skill::HITS().get().id().unwrap()) as f64) * 0.2) as i32;
                    let success_point: Point = if player.get_y() > 830 { Point::new(369, 829) } else { Point::new(367, 831) };
                    let fail_point: Point = if player.get_y() > 830 { Point::new(383, 836) } else { Point::new(383, 833) };
                    Functions::mes(&arr!([s("You jump out onto the stone")]));
                    player.teleport(368, 830);
                    Functions::delay_1(3).await;
                    if cross {
                        Functions::mes(&arr!([s("You successfully cross the river")]));
                        player.teleport(success_point.get_x(), success_point.get_y());
                        player.inc_exp(Skill::AGILITY().get().id().unwrap(), 80, true);
                    } else {
                        Functions::mes(&arr!([s("You slip and fall into the river")]));
                        player.damage(damage);
                        player.teleport(fail_point.get_x(), fail_point.get_y());
                    }
                }
                _ => {}
            }
        })
    }
    pub fn wearing_skillcape(&self, player: &Player) -> bool {
        return player.get_carried_items().get_equipment().has_equipped(ItemId::AGILITY_CAPE.id());
    }
    pub fn succeed(&self, player: &Player, req: i32) -> bool {
        if self.wearing_skillcape(player) {
            return true;
        }
        return Formulae::calc_production_successful_legacy(req, Functions::get_current_level(player, Skill::AGILITY().get().id().unwrap()), false, req + 30);
    }
    pub fn succeed_3(&self, player: &Player, req: i32, lvl_stop_fail: i32) -> bool {
        if self.wearing_skillcape(player) {
            return true;
        }
        return Formulae::calc_production_successful_legacy(req, Functions::get_current_level(player, Skill::AGILITY().get().id().unwrap()), true, lvl_stop_fail);
    }
    pub fn block_use_loc(&self, player: &Player, obj: &GameObject, item: &Item) -> bool {
        return obj.get_id() == AgilityShortcuts::GREW_ISLAND_ROPE_ATTACH && item.get_catalog_id() == ItemId::ROPE.id();
    }
    pub fn on_use_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == AgilityShortcuts::GREW_ISLAND_ROPE_ATTACH && item.get_catalog_id() == ItemId::ROPE.id() {
                player.message(&s("you tie the rope to the tree"));
                player.get_carried_items().remove(&Item::new(ItemId::ROPE.id()));
                player.get_world().replace_game_object(obj, &GameObject::new_5(&player.get_world(), &obj.get_location(), 663, obj.get_direction(), obj.get_type()));
                player.get_world().delayed_spawn_object(&obj.get_loc(), 60000);
            }
        })
    }
}
