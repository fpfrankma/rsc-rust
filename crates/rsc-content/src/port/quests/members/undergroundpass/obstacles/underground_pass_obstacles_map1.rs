// Translated from com.openrsc.server.plugins.authentic.quests.members.undergroundpass.obstacles.UndergroundPassObstaclesMap1 by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub UndergroundPassObstaclesMap1(UndergroundPassObstaclesMap1Fields): Obj, "com.openrsc.server.plugins.authentic.quests.members.undergroundpass.obstacles.UndergroundPassObstaclesMap1" [OpLocTrigger] {
    }
    methods {
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, cmd| UndergroundPassObstaclesMap1::of(this).block_op_loc(player, obj, cmd);
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, cmd| UndergroundPassObstaclesMap1::of(this).on_op_loc(player, obj, cmd);
    }
}

impl UndergroundPassObstaclesMap1 {
    #[allow(non_snake_case)]
    pub fn UNDERGROUND_CAVE() -> &'static Field<i32> {
        static_field!(i32 = 725)
    }
    #[allow(non_snake_case)]
    pub fn CRUMBLED_ROCK() -> &'static Field<i32> {
        static_field!(i32 = 728)
    }
    #[allow(non_snake_case)]
    pub fn FIRST_SWAMP() -> &'static Field<i32> {
        static_field!(i32 = 754)
    }
    #[allow(non_snake_case)]
    pub fn PILE_OF_MUD_MAP_LEVEL_1() -> &'static Field<i32> {
        static_field!(i32 = 767)
    }
    #[allow(non_snake_case)]
    pub fn LEVER() -> &'static Field<i32> {
        static_field!(i32 = 733)
    }
    #[allow(non_snake_case)]
    pub fn BLESSED_SPIDER_SWAMP_OBJ() -> &'static Field<i32> {
        static_field!(i32 = 795)
    }
    #[allow(non_snake_case)]
    pub fn CLEAR_ROCKS() -> &'static Field<i32> {
        static_field!(i32 = 772)
    }
    #[allow(non_snake_case)]
    pub fn DROP_DOWN_LEDGE() -> &'static Field<i32> {
        static_field!(i32 = 812)
    }
    #[allow(non_snake_case)]
    pub fn CLEAR_ROCKS_INIT_WEST() -> &'static Field<i32> {
        static_field!(i32 = 796)
    }
    #[allow(non_snake_case)]
    pub fn CLEAR_ROCKS_INIT_EAST() -> &'static Field<i32> {
        static_field!(i32 = 797)
    }
    #[allow(non_snake_case)]
    pub fn MAIN_ROCKS() -> &'static Field<Array<i32>> {
        static_field!(Array<i32> = arr!([731, 737, 738, 739, 740, 741, 742, 743, 744, 745, 746, 747, 748, 749]))
    }
    #[allow(non_snake_case)]
    pub fn MAIN_LEDGE() -> &'static Field<Array<i32>> {
        static_field!(Array<i32> = arr!([732, 750, 751, 752, 753]))
    }
    #[allow(non_snake_case)]
    pub fn FAIL_SWAMP_ROCKS() -> &'static Field<Array<i32>> {
        static_field!(Array<i32> = arr!([756, 757, 758, 759, 760, 762, 763, 764, 765, 766]))
    }
    #[allow(non_snake_case)]
    pub fn READ_ROCKS() -> &'static Field<Array<i32>> {
        static_field!(Array<i32> = arr!([832, 833, 834, 835, 923, 922, 881]))
    }
    #[allow(non_snake_case)]
    pub fn SPEAR_ROCKS() -> &'static Field<Array<i32>> {
        static_field!(Array<i32> = arr!([806, 807, 808, 809, 810, 811, 882, 883]))
    }
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, cmd: &Str) -> bool {
        return obj.get_id() == UndergroundPassObstaclesMap1::UNDERGROUND_CAVE().get() || obj.get_id() == UndergroundPassObstaclesMap1::CRUMBLED_ROCK().get() || Functions::in_array(obj.get_id(), &UndergroundPassObstaclesMap1::READ_ROCKS().get()) || Functions::in_array(obj.get_id(), &UndergroundPassObstaclesMap1::MAIN_ROCKS().get()) || Functions::in_array(obj.get_id(), &UndergroundPassObstaclesMap1::MAIN_LEDGE().get()) || obj.get_id() == UndergroundPassObstaclesMap1::FIRST_SWAMP().get() || Functions::in_array(obj.get_id(), &UndergroundPassObstaclesMap1::FAIL_SWAMP_ROCKS().get()) || obj.get_id() == UndergroundPassObstaclesMap1::PILE_OF_MUD_MAP_LEVEL_1().get() || obj.get_id() == UndergroundPassObstaclesMap1::LEVER().get() || obj.get_id() == UndergroundPassObstaclesMap1::BLESSED_SPIDER_SWAMP_OBJ().get() || obj.get_id() == UndergroundPassObstaclesMap1::CLEAR_ROCKS().get() || obj.get_id() == UndergroundPassObstaclesMap1::CLEAR_ROCKS_INIT_WEST().get() || obj.get_id() == UndergroundPassObstaclesMap1::CLEAR_ROCKS_INIT_EAST().get() || obj.get_id() == UndergroundPassObstaclesMap1::DROP_DOWN_LEDGE().get() || Functions::in_array(obj.get_id(), &UndergroundPassObstaclesMap1::SPEAR_ROCKS().get());
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, cmd: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == UndergroundPassObstaclesMap1::UNDERGROUND_CAVE().get() {
                match player.get_quest_stage(ServerConstantsQuests::UNDERGROUND_PASS) {
                    0 => {
                        if player.get_quest_stage(ServerConstantsQuests::BIOHAZARD) != -1 {
                            player.message(&s("You must first complete the biohazard quest..."));
                            player.message(&s("...before you can enter"));
                        } else {
                            player.message(&s("you must talk to king lathas before you can enter"));
                        }
                    }
                    1 => {
                        let koftik: Npc = Functions::ifnearvisnpc(player, NpcId::KOFTIK_ARDOUGNE.id(), 10);
                        if !koftik.is_null() {
                            UndergroundPassKoftik::koftik_enter_cave_dialogue(player, &koftik).await;
                        }
                    }
                    2 | 3 | 4 | 5 | 6 | 7 | 8 | -1 => {
                        Functions::mes(&arr!([s("you cautiously enter the cave")]));
                        Functions::delay_1(3).await;
                        player.teleport(673, 3420);
                    }
                    _ => {}
                }
            } else if obj.get_id() == UndergroundPassObstaclesMap1::CRUMBLED_ROCK().get() {
                Functions::mes(&arr!([s("you climb the rock pile")]));
                Functions::delay_1(3).await;
                player.teleport(713, 581);
            } else if Functions::in_array(obj.get_id(), &UndergroundPassObstaclesMap1::READ_ROCKS().get()) {
                Functions::mes(&arr!([s("the writing seems to have been scracthed...")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("..into the rock with bare hands, it reads..")]));
                Functions::delay_1(3).await;
                if obj.get_id() == 832 {
                    ActionSender::send_box(player, &s("@red@All those who thirst for knowledge%@red@Bow down to the lord.% %@red@All you that crave eternal life%@red@Come and meet your God.% %@red@For no man nor beast can cast a spell%@red@Against the wake of eternal hell."), true);
                } else if obj.get_id() == 833 {
                    ActionSender::send_box(player, &s("@red@Most men do live in fear of death%@red@That it might steal their soul.% %@red@Some work and pray to shield their life%@red@From the ravages of the cold.% %@red@But only those who embrace the end%@red@Can truly make their life extend.% %@red@And when all hope begins to fade% %@red@look above and use nature as your aid"), true);
                } else if obj.get_id() == 834 {
                    ActionSender::send_box(player, &s("@red@And now our God has given us%@red@One who is from our own.% %@red@A saviour who once sat upon%@red@His father's glorious thrown.% %@red@It is in your name that we will lead the attack Iban%@red@son of Zamorak!"), true);
                } else if obj.get_id() == 835 {
                    ActionSender::send_box(player, &s("@red@Here lies the sacred font%@red@Where the great Iban will bless all his disciples%@red@in the name of evil.% %@red@Here the forces of darkness are so concentrated they rise%@red@when they detect any positive force close by"), true);
                } else if obj.get_id() == 923 {
                    ActionSender::send_box(player, &s("@red@Ibans Shadow% %@red@Then came the hard part: recreating the parts of a man%@red@that cannot be seen or touched: those intangible things%@red@that are life itself. Using all the mystical force that I could%@red@muster, I performed the ancient ritual of Incantia, a spell%@red@so powerful that it nearly stole the life from my frail and%@red@withered body. Opening my eyes again, I saw the three%@red@demons that had been summoned. Standing in a triangle,%@red@their energy was focused on the doll. These demons%@red@would be the keepers of Iban's shadow. Black as night,%@red@their shared spirit would follow his undead body like an%@red@angel of death."), true);
                } else if obj.get_id() == 922 {
                    ActionSender::send_box(player, &s("% %@red@Crumbling some of the dove's bones onto the doll, I cast%@red@my mind's eye onto Iban's body. My ritual was complete,%@red@soon he would be coming to life. I, Kardia, had resurrected%@red@the legendary Iban, the most powerful evil being ever to%@red@take human form. And I alone knew that the same%@red@process that I had used to create him, was also capable%@red@of destroying him.% %@red@But now I was exhausted. As I closed my eyes to sleep, I%@red@was settled by a strange feeling of contentment%@red@anticipation of the evil that Iban would soon unleash."), true);
                } else if obj.get_id() == 881 {
                    ActionSender::send_box(player, &s("@red@Leave this battered corpse be% %@red@For now he lives as spirit alone% %@red@Let his flesh rest and become one with the earth% %@red@As it is the soil that shall rise to protect him% %@red@Only as flesh becomes dust, as wood becomes ash...% %@red@..will Iban's corpse embrace nature and finally rest"), true);
                }
            } else if Functions::in_array(obj.get_id(), &UndergroundPassObstaclesMap1::MAIN_ROCKS().get()) {
                UndergroundPassObstaclesMap1::do_rock(obj, player, Functions::get_current_level(player, Skill::HITS().get().id().unwrap()) / 42 + 1, true, -1).await;
            } else if obj.get_id() == UndergroundPassObstaclesMap1::FIRST_SWAMP().get() {
                Functions::mes(&arr!([s("you try to cross but you're unable to")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("the swamp seems to cling to your legs")]));
                Functions::delay_1(3).await;
                player.message(&s("you slowly feel yourself being dragged below"));
                Functions::say_3(player, &null(), &arr!([s("gulp!")])).await;
                player.teleport(674, 3462);
                Functions::say_3(player, &null(), &arr!([s("aargh")])).await;
                player.damage(Functions::get_current_level(player, Skill::HITS().get().id().unwrap()) / 42 + 1);
                Functions::delay_1(3).await;
                player.teleport(677, 3462);
                Functions::delay().await;
                player.teleport(680, 3465);
                Functions::delay().await;
                player.teleport(682, 3462);
                Functions::delay().await;
                player.teleport(683, 3465);
                Functions::delay().await;
                player.teleport(685, 3464);
                Functions::delay().await;
                player.teleport(687, 3462);
                Functions::delay().await;
                Functions::say_3(player, &null(), &arr!([s("aargh")])).await;
                player.damage(Functions::get_current_level(player, Skill::HITS().get().id().unwrap()) / 42 + 1);
                player.teleport(690, 3461);
                Functions::mes(&arr!([s("you tumble deep into the cravass")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("and land battered and bruised at the base")]));
                Functions::delay_1(3).await;
            } else if Functions::in_array(obj.get_id(), &UndergroundPassObstaclesMap1::FAIL_SWAMP_ROCKS().get()) {
                UndergroundPassObstaclesMap1::do_rock(obj, player, Functions::get_current_level(player, Skill::HITS().get().id().unwrap()) / 42 + 1, true, -1).await;
            } else if obj.get_id() == UndergroundPassObstaclesMap1::PILE_OF_MUD_MAP_LEVEL_1().get() {
                Functions::mes(&arr!([s("you climb up the mud pile")]));
                Functions::delay_1(3).await;
                player.teleport(685, 3420);
                Functions::mes(&arr!([s("it leads into darkness, the stench is almost unbearable")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("you surface by the swamp, covered in muck")]));
                Functions::delay_1(3).await;
            } else if Functions::in_array(obj.get_id(), &UndergroundPassObstaclesMap1::MAIN_LEDGE().get()) {
                UndergroundPassObstaclesMap1::do_ledge(obj, player, Functions::get_current_level(player, Skill::HITS().get().id().unwrap()) / 42 + 1).await;
            } else if obj.get_id() == UndergroundPassObstaclesMap1::LEVER().get() {
                Functions::mes(&arr!([s("you pull back on the old lever")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("the bridge slowly lowers")]));
                Functions::delay_1(3).await;
                let bridge_open: GameObject = GameObject::new_5(&obj.get_world(), &Point::location(704, 3417), 727, 2, 0);
                let bridge_closed: GameObject = GameObject::new_5(&obj.get_world(), &Point::location(704, 3417), 726, 2, 0);
                bridge_open.get_world().register_game_object(&bridge_open);
                bridge_closed.get_world().delayed_spawn_object(&bridge_closed.get_loc(), 10000);
                player.teleport(709, 3420);
                Functions::delay().await;
                player.teleport(706, 3420);
                Functions::delay().await;
                player.teleport(703, 3420);
                player.message(&s("you cross the bridge"));
            } else if obj.get_id() == UndergroundPassObstaclesMap1::BLESSED_SPIDER_SWAMP_OBJ().get() {
                Functions::mes(&arr!([s("you step in rancid swamp")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("it clings to your feet, you cannot cross")]));
                Functions::delay_1(3).await;
            } else if obj.get_id() == UndergroundPassObstaclesMap1::CLEAR_ROCKS().get() || obj.get_id() == UndergroundPassObstaclesMap1::CLEAR_ROCKS_INIT_WEST().get() || obj.get_id() == UndergroundPassObstaclesMap1::CLEAR_ROCKS_INIT_EAST().get() {
                if player.get_x() == 695 && (player.get_y() == 3436 || player.get_y() == 3435) {
                    player.teleport(695, 3435);
                    return;
                }
                if obj.get_id() == UndergroundPassObstaclesMap1::CLEAR_ROCKS_INIT_WEST().get() && player.get_x() > obj.get_x() && player.get_y() == obj.get_y() {
                    player.teleport(obj.get_x() + 1, obj.get_y());
                } else if obj.get_id() == UndergroundPassObstaclesMap1::CLEAR_ROCKS_INIT_EAST().get() && player.get_x() < obj.get_x() && player.get_y() == obj.get_y() {
                    player.teleport(obj.get_x() + 1, obj.get_y());
                }
                Functions::mes(&arr!([s("you move the rocks from your path")]));
                Functions::delay_1(3).await;
                if obj.get_id() != UndergroundPassObstaclesMap1::CLEAR_ROCKS().get() {
                    let new_rocks: GameObject = GameObject::new_5(&player.get_world(), &obj.get_location(), UndergroundPassObstaclesMap1::CLEAR_ROCKS().get(), obj.get_direction(), obj.get_type());
                    Functions::changeloc(obj, &new_rocks);
                }
                player.message(&s("you hear a strange mechanical sound"));
                let check_obj: GameObject = player.get_view_area().get_game_object_3(UndergroundPassObstaclesMap1::CLEAR_ROCKS().get(), obj.get_x(), obj.get_y());
                Functions::changeloc_3(&check_obj, 3000, UndergroundPassObstaclesMap1::CLEAR_ROCKS().get() + 1);
                player.damage(((Functions::get_current_level(player, Skill::HITS().get().id().unwrap()) as f64) * 0.2) as i32);
                Functions::say_3(player, &null(), &arr!([s("aaarrghhh")])).await;
                Functions::mes(&arr!([s("You've triggered a trap")]));
                Functions::delay_1(3).await;
            } else if Functions::in_array(obj.get_id(), &UndergroundPassObstaclesMap1::SPEAR_ROCKS().get()) {
                if cmd.equals_ignore_case(&s("step over")) {
                    Functions::mes(&arr!([s("you step over the rock")]));
                    Functions::delay_1(3).await;
                    player.message(&s("you feel a thread tug at your boot"));
                    player.message(&s("it's a trap"));
                    player.teleport(obj.get_x(), obj.get_y());
                    obj.get_world().replace_game_object(obj, &GameObject::new_5(&obj.get_world(), &obj.get_location(), 805, obj.get_direction(), obj.get_type()));
                    obj.get_world().delayed_spawn_object(&obj.get_loc(), 5000);
                    player.damage(Functions::get_current_level(player, Skill::HITS().get().id().unwrap()) / 6 + 1);
                    Functions::say_3(player, &null(), &arr!([s("aaarghh")])).await;
                } else {
                    Functions::mes(&arr!([s("you search the rock")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("you find a trip wire")]));
                    Functions::delay_1(3).await;
                    player.message(&s("do you wish to disarm the trap?"));
                    let menu: i32 = Functions::multi(player, &arr!([s("yes, i'll have a go"), s("no chance")])).await;
                    if menu == 0 {
                        Functions::mes(&arr!([s("you carefully try and diconnect the trip wire")]));
                        Functions::delay_1(3).await;
                        if self.succeed(player, 1) {
                            player.message(&s("you manage to delay the trap.."));
                            player.message(&s("...long enough to cross the rocks"));
                            if obj.get_x() == player.get_x() + 1 {
                                player.teleport(obj.get_x() + 1, obj.get_y());
                            } else {
                                player.teleport(obj.get_x() - 1, obj.get_y());
                            }
                        } else {
                            player.message(&s("but the trap activates"));
                            player.teleport(obj.get_x(), obj.get_y());
                            obj.get_world().replace_game_object(obj, &GameObject::new_5(&obj.get_world(), &obj.get_location(), 805, obj.get_direction(), obj.get_type()));
                            obj.get_world().delayed_spawn_object(&obj.get_loc(), 5000);
                            player.damage(Functions::get_current_level(player, Skill::HITS().get().id().unwrap()) / 6 + 1);
                            Functions::say_3(player, &null(), &arr!([s("aaarghh")])).await;
                        }
                    } else if menu == 1 {
                        player.message(&s("you back away from the trap"));
                    }
                }
            } else if obj.get_id() == UndergroundPassObstaclesMap1::DROP_DOWN_LEDGE().get() {
                player.message(&s("you drop down to the cave floor"));
                player.teleport(706, 3439);
            }
        })
    }
    pub fn succeed(&self, player: &Player, req: i32) -> bool {
        let mut level_difference: i32 = Functions::get_current_level(player, Skill::THIEVING().get().id().unwrap()) - req;
        let percent: i32 = Functions::random(1, 100);
        if level_difference < 0 {
            return true;
        }
        if level_difference >= 15 {
            level_difference = 70;
        }
        if level_difference >= 20 {
            level_difference = 80;
        } else {
            level_difference = 40 + level_difference;
        }
        return percent <= level_difference;
    }
    pub fn do_ledge<'a>(object: &'a GameObject, player: &'a Player, damage: i32) -> Later<'a, ()> {
        Box::pin(async move {
            player.message(&s("you climb the ledge"));
            let fail_ledge: bool = !Formulae::calc_production_successful_legacy(1, player.get_skills().get_level(Skill::AGILITY().get().id().unwrap()), false, 71);
            if !object.is_null() && !fail_ledge {
                if object.get_direction() == 2 || object.get_direction() == 6 {
                    if object.get_x() == player.get_x() - 1 && object.get_y() == player.get_y() {
                        if object.get_id() == 753 {
                            player.message(&s("and drop down to the cave floor"));
                            Functions::teleport(player, object.get_x() - 2, object.get_y());
                        } else {
                            player.message(&s("and drop down to the cave floor"));
                            Functions::teleport(player, object.get_x() - 1, object.get_y());
                        }
                    } else if object.get_x() == player.get_x() + 1 && object.get_y() == player.get_y() {
                        if object.get_id() == 753 {
                            player.message(&s("and drop down to the cave floor"));
                            Functions::teleport(player, object.get_x() + 2, object.get_y());
                        } else {
                            player.message(&s("and drop down to the cave floor"));
                            Functions::teleport(player, object.get_x() + 1, object.get_y());
                        }
                    }
                }
                if object.get_direction() == 4 || object.get_direction() == 0 {
                    if object.get_x() == player.get_x() && object.get_y() == player.get_y() + 1 {
                        Functions::teleport(player, object.get_x(), object.get_y() + 1);
                        player.message(&s("and drop down to the cave floor"));
                    } else if object.get_x() == player.get_x() && object.get_y() == player.get_y() - 1 {
                        Functions::teleport(player, object.get_x(), object.get_y() - 1);
                    }
                }
            } else {
                player.message(&s("but you slip"));
                player.damage(damage);
                Functions::say_3(player, &null(), &arr!([s("aargh")])).await;
            }
        })
    }
    pub fn do_rock<'a>(object: &'a GameObject, player: &'a Player, damage: i32, event_message: bool, spike_location: i32) -> Later<'a, ()> {
        Box::pin(async move {
            player.message(&s("you climb onto the rock"));
            let fail_rock: bool = !Formulae::calc_production_successful_legacy(1, player.get_skills().get_level(Skill::AGILITY().get().id().unwrap()), false, 71);
            if !object.is_null() && !fail_rock {
                if object.get_direction() == 1 || object.get_direction() == 2 || object.get_direction() == 4 || object.get_direction() == 3 {
                    if object.get_x() == player.get_x() - 1 && object.get_y() == player.get_y() {
                        Functions::teleport(player, object.get_x() - 1, object.get_y());
                    } else if object.get_x() == player.get_x() + 1 && object.get_y() == player.get_y() {
                        Functions::teleport(player, object.get_x() + 1, object.get_y());
                    } else if object.get_x() == player.get_x() && object.get_y() == player.get_y() + 1 {
                        if object.get_id() == 749 {
                            Functions::teleport(player, object.get_x(), object.get_y() + 1);
                        } else {
                            Functions::teleport(player, object.get_x() + 1, object.get_y());
                        }
                    } else if object.get_x() == player.get_x() && object.get_y() == player.get_y() - 1 {
                        if object.get_id() == 749 {
                            Functions::teleport(player, object.get_x(), object.get_y() - 1);
                        } else {
                            Functions::teleport(player, object.get_x() + 1, object.get_y());
                        }
                    }
                }
                if object.get_direction() == 6 {
                    if object.get_x() == player.get_x() && object.get_y() == player.get_y() + 1 {
                        Functions::teleport(player, object.get_x(), object.get_y() + 1);
                    } else if object.get_x() == player.get_x() && object.get_y() == player.get_y() - 1 {
                        Functions::teleport(player, object.get_x(), object.get_y() - 1);
                    } else if object.get_x() == player.get_x() - 1 && object.get_y() == player.get_y() {
                        Functions::teleport(player, object.get_x() + 1, object.get_y() + 1);
                    } else if object.get_x() == player.get_x() + 1 && object.get_y() == player.get_y() {
                        Functions::teleport(player, object.get_x(), object.get_y() + 1);
                    }
                }
                if object.get_direction() == 0 {
                    if object.get_x() == player.get_x() - 1 && object.get_y() == player.get_y() {
                        Functions::teleport(player, object.get_x() - 1, object.get_y());
                    } else if object.get_x() == player.get_x() + 1 && object.get_y() == player.get_y() {
                        Functions::teleport(player, object.get_x() + 1, object.get_y());
                    } else if object.get_x() == player.get_x() && object.get_y() == player.get_y() + 1 {
                        Functions::teleport(player, object.get_x(), object.get_y() + 1);
                    } else if object.get_x() == player.get_x() && object.get_y() == player.get_y() - 1 {
                        Functions::teleport(player, object.get_x(), object.get_y() - 1);
                    }
                }
                if object.get_direction() == 7 {
                    if object.get_x() == player.get_x() - 1 && object.get_y() == player.get_y() {
                        Functions::teleport(player, object.get_x() - 1, object.get_y() - 1);
                    } else if object.get_x() == player.get_x() + 1 && object.get_y() == player.get_y() {
                        Functions::teleport(player, object.get_x() + 1, object.get_y());
                    } else if object.get_x() == player.get_x() && object.get_y() == player.get_y() + 1 {
                        Functions::teleport(player, object.get_x(), object.get_y() + 1);
                    } else if object.get_x() == player.get_x() && object.get_y() == player.get_y() - 1 {
                        Functions::teleport(player, object.get_x() + 1, object.get_y());
                    }
                }
                player.message(&s("and step down the other side"));
            } else {
                player.message(&s("but you slip"));
                player.damage(damage);
                if spike_location == 1 {
                    player.teleport(743, 3475);
                } else if spike_location == 2 {
                    player.teleport(748, 3482);
                } else if spike_location == 3 {
                    player.teleport(738, 3483);
                } else if spike_location == 4 {
                    player.teleport(736, 3475);
                } else if spike_location == 5 {
                    player.teleport(730, 3478);
                }
                Functions::say_3(player, &null(), &arr!([s("aargh")])).await;
            }
            if event_message {
                player.get_world().get_server().get_game_event_handler().add(&UndergroundPassMessages::new(&player.get_world(), player, 640 * DataConversions::random(3, 15)));
            }
        })
    }
}
