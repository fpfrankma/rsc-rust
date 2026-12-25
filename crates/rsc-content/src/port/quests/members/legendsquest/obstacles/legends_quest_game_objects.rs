// Translated from com.openrsc.server.plugins.authentic.quests.members.legendsquest.obstacles.LegendsQuestGameObjects by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub LegendsQuestGameObjects(LegendsQuestGameObjectsFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.legendsquest.obstacles.LegendsQuestGameObjects" [TakeObjTrigger, OpLocTrigger, UseLocTrigger] {
        refillable: Array<i32>,
        refilled: Array<i32>,
    }
    methods {
        TAKE_OBJ_TRIGGER_BLOCK_TAKE_OBJ: fn(&Obj, &Player, &GroundItem) -> bool = |this, player, i| LegendsQuestGameObjects::of(this).block_take_obj(player, i);
        TAKE_OBJ_TRIGGER_ON_TAKE_OBJ: for<'b> fn(&'b Obj, &'b Player, &'b GroundItem) -> Later<'b, ()> = |this, player, i| LegendsQuestGameObjects::of(this).on_take_obj(player, i);
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| LegendsQuestGameObjects::of(this).block_op_loc(player, obj, command);
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, command| LegendsQuestGameObjects::of(this).on_op_loc(player, obj, command);
        USE_LOC_TRIGGER_BLOCK_USE_LOC: fn(&Obj, &Player, &GameObject, &Item) -> bool = |this, player, obj, item| LegendsQuestGameObjects::of(this).block_use_loc(player, obj, item);
        USE_LOC_TRIGGER_ON_USE_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Item) -> Later<'b, ()> = |this, player, obj, item| LegendsQuestGameObjects::of(this).on_use_loc(player, obj, item);
    }
}

impl LegendsQuestGameObjects {
    pub const LEGENDS_CUPBOARD: i32 = 1149;
    pub const GRAND_VIZIERS_DESK: i32 = 1177;
    pub const TOTEM_POLE: i32 = 1169;
    pub const ROCK: i32 = 1151;
    pub const TALL_REEDS: i32 = 1163;
    pub const SHALLOW_WATER: i32 = 582;
    pub const CRATE: i32 = 1144;
    pub const CRUDE_BED: i32 = 1162;
    pub const CRUDE_DESK: i32 = 1032;
    pub const TABLE: i32 = 1161;
    pub const BOOKCASE: i32 = 931;
    pub const CAVE_ENTRANCE_LEAVE_DUNGEON: i32 = 1158;
    pub const CAVE_ENTRANCE_FROM_BOULDERS: i32 = 1159;
    pub const CAVE_ANCIENT_WOODEN_DOORS: i32 = 1160;
    pub const HEAVY_METAL_GATE: i32 = 1033;
    pub const HALF_BURIED_REMAINS: i32 = 1168;
    pub const CARVED_ROCK: i32 = 1037;
    pub const WOODEN_BEAM: i32 = 1156;
    pub const ROPE_UP: i32 = 1167;
    pub const RED_EYE_ROCK: i32 = 1148;
    pub const ANCIENT_LAVA_FURNACE: i32 = 1146;
    pub const CAVERNOUS_OPENING: i32 = 1145;
    pub const ECHNED_ZEKIN_ROCK: i32 = 1116;
    pub const FERTILE_EARTH: i32 = 1113;
    pub const BABY_YOMMI_TREE: i32 = 1112;
    pub const YOMMI_TREE: i32 = 1107;
    pub const DEAD_YOMMI_TREE: i32 = 1141;
    pub const GROWN_YOMMI_TREE: i32 = 1108;
    pub const ROTTEN_YOMMI_TREE: i32 = 1172;
    pub const CHOPPED_YOMMI_TREE: i32 = 1109;
    pub const TRIMMED_YOMMI_TREE: i32 = 1110;
    pub const CRAFTED_TOTEM_POLE: i32 = 1111;
    #[allow(non_snake_case)]
    pub fn SMASH_BOULDERS() -> &'static Field<Array<i32>> {
        static_field!(Array<i32> = arr!([1117, 1184, 1185]))
    }
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        self.f().refillable.set(arr!([1188, 1266, 21, 140, 341, 465]));
        self.f().refilled.set(arr!([1189, 1267, 50, 141, 342, 464]));
    }
    pub fn block_take_obj(&self, player: &Player, i: &GroundItem) -> bool {
        let ground_item_id: i32 = i.get_id();
        let ground_item_x: i32 = i.get_x();
        let ground_item_y: i32 = i.get_y();
        return ground_item_id == ItemId::OPAL.id() && ground_item_x == 471 && ground_item_y == 3722 || ground_item_id == ItemId::EMERALD.id() && ground_item_x == 474 && ground_item_y == 3730 || ground_item_id == ItemId::RUBY.id() && ground_item_x == 471 && ground_item_y == 3734 || ground_item_id == ItemId::DIAMOND.id() && ground_item_x == 466 && ground_item_y == 3739 || ground_item_id == ItemId::SAPPHIRE.id() && ground_item_x == 460 && ground_item_y == 3737 || ground_item_id == ItemId::RED_TOPAZ.id() && ground_item_x == 464 && ground_item_y == 3730 || ground_item_id == ItemId::JADE.id() && ground_item_x == 469 && ground_item_y == 3728;
    }
    pub fn on_take_obj<'a>(&'a self, player: &'a Player, i: &'a GroundItem) -> Later<'a, ()> {
        Box::pin(async move {
            let gem_array: Array<i32> = arr!([ItemId::OPAL.id(), ItemId::EMERALD.id(), ItemId::RUBY.id(), ItemId::DIAMOND.id(), ItemId::SAPPHIRE.id(), ItemId::RED_TOPAZ.id(), ItemId::JADE.id()]);
            let mut attach_mode: i32 = 0;
            let this_gem_id: i32 = i.get_id();
            for gem_id in gem_array.each() {
                attach_mode += 1;
                if this_gem_id == gem_id {
                    break;
                }
            }
            if player.get_cache().has_key(&cat!("legends_attach_", attach_mode)) && player.get_cache().get_int(&cat!("legends_attach_", attach_mode)) == 1 {
                Functions::mes(&arr!([cat!("You take the ", i.get_def().get_name(), ".")]));
                player.get_world().unregister_item(i);
                Functions::give(player, this_gem_id, 1);
                player.get_cache().remove(&cat!("legends_attach_", attach_mode));
            }
        })
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        return Functions::in_array_object_objects(&obj.get_id().obj(), &arr!([LegendsQuestGameObjects::GRAND_VIZIERS_DESK.obj(), LegendsQuestGameObjects::LEGENDS_CUPBOARD.obj(), LegendsQuestGameObjects::TOTEM_POLE.obj(), LegendsQuestGameObjects::ROCK.obj(), LegendsQuestGameObjects::TALL_REEDS.obj(), LegendsQuestGameObjects::SHALLOW_WATER.obj(), LegendsQuestGameObjects::CAVE_ENTRANCE_LEAVE_DUNGEON.obj(), LegendsQuestGameObjects::CRATE.obj(), LegendsQuestGameObjects::TABLE.obj(), LegendsQuestGameObjects::BOOKCASE.obj(), LegendsQuestGameObjects::CAVE_ENTRANCE_FROM_BOULDERS.obj(), LegendsQuestGameObjects::CRUDE_DESK.obj(), LegendsQuestGameObjects::CAVE_ANCIENT_WOODEN_DOORS.obj(), LegendsQuestGameObjects::HEAVY_METAL_GATE.obj(), LegendsQuestGameObjects::HALF_BURIED_REMAINS.obj(), LegendsQuestGameObjects::CARVED_ROCK.obj(), LegendsQuestGameObjects::WOODEN_BEAM.obj(), Object::from(LegendsQuestGameObjects::WOODEN_BEAM + 1), LegendsQuestGameObjects::ROPE_UP.obj(), LegendsQuestGameObjects::RED_EYE_ROCK.obj(), LegendsQuestGameObjects::ANCIENT_LAVA_FURNACE.obj(), LegendsQuestGameObjects::CAVERNOUS_OPENING.obj(), LegendsQuestGameObjects::ECHNED_ZEKIN_ROCK.obj(), LegendsQuestGameObjects::CRAFTED_TOTEM_POLE.obj(), Object::from(LegendsQuestGameObjects::TOTEM_POLE + 1)])) || Functions::in_array(obj.get_id(), &LegendsQuestGameObjects::SMASH_BOULDERS().get()) || obj.get_id() == LegendsQuestGameObjects::CRUDE_BED && command.equals_ignore_case(&s("search"));
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == LegendsQuestGameObjects::ECHNED_ZEKIN_ROCK {
                if player.get_quest_stage(ServerConstantsQuests::LEGENDS_QUEST) == 8 {
                    Functions::mes(&arr!([s("The rock moves quite easily.")]));
                    Functions::delay_1(2).await;
                    player.message(&s("And the spirit of Echned Zekin seems to have disapeared."));
                    Functions::changeloc_3(obj, 10000, LegendsQuestGameObjects::SHALLOW_WATER);
                    return;
                }
                let mut echned: Npc = Functions::ifnearvisnpc(player, NpcId::ECHNED_ZEKIN.id(), 2);
                if echned.is_null() {
                    Functions::mes(&arr!([s("A thick, green mist seems to emanate from the water...")]));
                    Functions::delay_1(2).await;
                    Functions::mes(&arr!([s("It slowly congeals into the shape of a body...")]));
                    Functions::delay_1(2).await;
                    echned = Functions::addnpc_6(player, NpcId::ECHNED_ZEKIN.id(), player.get_x(), player.get_y(), 0, TimeUnit::SECONDS.to_millis(180) as i32);
                    if !echned.is_null() {
                        Functions::delay_1(2).await;
                        Functions::mes_2(&echned, &arr!([s("Which slowly floats towards you.")]));
                        Functions::delay_1(2).await;
                        echned.initialize_talk_script(player);
                    }
                    return;
                }
                if !echned.is_null() {
                    echned.initialize_talk_script(player);
                }
            } else if obj.get_id() == LegendsQuestGameObjects::CAVERNOUS_OPENING {
                if command.equals_ignore_case(&s("enter")) {
                    if player.get_y() >= 3733 {
                        player.message(&s("You enter the dark cave..."));
                        player.teleport(395, 3725);
                    } else {
                        if player.get_cache().has_key(&s("cavernous_opening")) || player.get_quest_stage(ServerConstantsQuests::LEGENDS_QUEST) == -1 {
                            Functions::mes(&arr!([s("You walk carefully into the darkness of the cavern..")]));
                            Functions::delay_1(2).await;
                            player.teleport(395, 3733);
                        } else {
                            Functions::mes(&arr!([s("You walk into an invisible barrier...")]));
                            Functions::delay_1(2).await;
                            Functions::mes(&arr!([s("Somekind of magical force will not allow you to pass into the cavern.")]));
                            Functions::delay().await;
                        }
                    }
                } else if command.equals_ignore_case(&s("search")) {
                    if player.get_cache().has_key(&s("cavernous_opening")) {
                        Functions::mes(&arr!([s("You can see a glowing crystal shape in the wall.")]));
                        Functions::delay_1(2).await;
                        Functions::mes(&arr!([s("It looks like the Crystal is magical, ")]));
                        Functions::delay_1(2).await;
                        Functions::mes(&arr!([s("it allows access to the cavern.")]));
                        Functions::delay_1(2).await;
                    } else {
                        Functions::mes(&arr!([s("You see a heart shaped depression in the wall next to the cavern.")]));
                        Functions::delay_1(2).await;
                        Functions::mes(&arr!([s("And a message reads...")]));
                        Functions::delay_1(2).await;
                        Functions::mes(&arr!([s("@gre@All ye who stand 'ere the dragons teeth,")]));
                        Functions::delay_1(2).await;
                        Functions::mes(&arr!([s("@gre@Place your full true heart and proceed...")]));
                        Functions::delay().await;
                    }
                }
            } else if obj.get_id() == LegendsQuestGameObjects::ANCIENT_LAVA_FURNACE {
                if command.equals_ignore_case(&s("look")) {
                    Functions::mes(&arr!([s("This is an ancient looking furnace.")]));
                    Functions::delay().await;
                } else if command.equals_ignore_case(&s("search")) {
                    Functions::mes(&arr!([s("You search the lava furnace.")]));
                    Functions::delay_1(2).await;
                    Functions::mes(&arr!([s("You find a small compartment that you may be able to use.")]));
                    Functions::delay_1(2).await;
                    Functions::mes(&arr!([s("Strangely, it looks as if it is designed for a specific purpose...")]));
                    Functions::delay_1(2).await;
                    Functions::mes(&arr!([s("to fuse things together at very high temperatures...")]));
                    Functions::delay().await;
                }
            } else if obj.get_id() == LegendsQuestGameObjects::RED_EYE_ROCK {
                Functions::mes(&arr!([s("These rocks look somehow manufactured..")]));
                Functions::delay().await;
            } else if obj.get_id() == LegendsQuestGameObjects::ROPE_UP {
                player.message(&s("You climb the rope back out again."));
                player.teleport(471, 3707);
            } else if obj.get_id() == LegendsQuestGameObjects::WOODEN_BEAM + 1 {
                if player.get_quest_stage(ServerConstantsQuests::LEGENDS_QUEST) >= 9 || self.block_descend_beam_post_quest(player) {
                    Functions::mes(&arr!([s("The rope snaps as you're about to climb down it.")]));
                    Functions::delay_1(2).await;
                    Functions::mes(&arr!([s("Perhaps you need a new rope.")]));
                    Functions::delay_1(2).await;
                    return;
                }
                Functions::mes(&arr!([s("This rope climb looks pretty dangerous,")]));
                Functions::delay_1(2).await;
                Functions::mes(&arr!([s("Are you sure you want to go down?")]));
                Functions::delay_1(2).await;
                let menu: i32 = Functions::multi(player, &arr!([s("Yes,I'll go down the rope..."), s("No way do I want to go down there.")])).await;
                if menu == 0 {
                    Functions::mes(&arr!([s("You prepare to climb down the rope...")]));
                    Functions::delay_1(2).await;
                    Functions::say_3(player, &null(), &arr!([s("! Gulp !")])).await;
                    Functions::delay_1(2).await;
                    if player.get_quest_stage(ServerConstantsQuests::LEGENDS_QUEST) >= 0 && !player.get_cache().has_key(&s("gujuo_potion")) || self.block_descend_beam_post_quest(player) {
                        Functions::mes(&arr!([s("...but a terrible fear grips you...")]));
                        Functions::delay_1(2).await;
                        player.message(&s("And you can go no further."));
                    } else {
                        let rnd: i32 = DataConversions::random(0, 4);
                        if rnd == 0 {
                            Functions::mes(&arr!([s("but fear stabs at your heart...")]));
                            Functions::delay_1(2).await;
                            Functions::mes(&arr!([s("and you lose concentration,")]));
                            Functions::delay_1(2).await;
                            Functions::mes(&arr!([s("you slip and fall....")]));
                            Functions::delay_1(2).await;
                            player.damage(DataConversions::random(10, 15));
                        } else {
                            Functions::mes(&arr!([s("And although fear stabs at your heart...")]));
                            Functions::delay_1(2).await;
                            Functions::mes(&arr!([s("You shimmey down the rope...")]));
                            Functions::delay_1(2).await;
                        }
                        player.teleport(426, 3707);
                    }
                } else if menu == 1 {
                    player.message(&s("You decide not to go down the rope."));
                }
            } else if obj.get_id() == LegendsQuestGameObjects::WOODEN_BEAM {
                player.message(&s("You search the wooden beam..."));
                if player.get_cache().has_key(&s("legends_wooden_beam")) {
                    player.message(&s("You search the wooden beam and find the rope you attached."));
                    Functions::changeloc_3(obj, 640 * 8, LegendsQuestGameObjects::WOODEN_BEAM + 1);
                } else {
                    Functions::mes(&arr!([s("You see nothing special about this...")]));
                    Functions::delay_1(2).await;
                    player.message(&s("Perhaps if you had a rope, it might be more functional."));
                }
            } else if obj.get_id() == LegendsQuestGameObjects::CARVED_ROCK {
                Functions::mes(&arr!([s("You see a delicate inscription on the rock, it says,")]));
                Functions::delay_1(2).await;
                Functions::mes(&arr!([s("@gre@'Once there were crystals to make the pool shine,'")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("@gre@'Ordered in stature to retrieve what's mine.'")]));
                Functions::delay().await;
                let mut gem: Str = s("");
                let mut gem_id: i32 = -1;
                let mut attached: bool = false;
                let mut attach_mode: i32 = -1;
                if obj.get_x() == 471 && obj.get_y() == 3722 {
                    gem = s("Opal");
                    gem_id = ItemId::OPAL.id();
                    attach_mode = 1;
                } else if obj.get_x() == 474 && obj.get_y() == 3730 {
                    gem = s("Emerald");
                    gem_id = ItemId::EMERALD.id();
                    attach_mode = 2;
                } else if obj.get_x() == 471 && obj.get_y() == 3734 {
                    gem = s("Ruby");
                    gem_id = ItemId::RUBY.id();
                    attach_mode = 3;
                } else if obj.get_x() == 466 && obj.get_y() == 3739 {
                    gem = s("Diamond");
                    gem_id = ItemId::DIAMOND.id();
                    attach_mode = 4;
                } else if obj.get_x() == 460 && obj.get_y() == 3737 {
                    gem = s("Sapphire");
                    gem_id = ItemId::SAPPHIRE.id();
                    attach_mode = 5;
                } else if obj.get_x() == 464 && obj.get_y() == 3730 {
                    gem = s("Topaz");
                    gem_id = ItemId::RED_TOPAZ.id();
                    attach_mode = 6;
                } else if obj.get_x() == 469 && obj.get_y() == 3728 {
                    gem = s("Jade");
                    gem_id = ItemId::JADE.id();
                    attach_mode = 7;
                }
                attached = player.get_cache().has_key(&cat!("legends_attach_", attach_mode));
                if !gem.equals(&s("")) && attached {
                    player.get_cache().set(&cat!("legends_attach_", attach_mode), 2);
                    if gem_id > -1 {
                        Functions::create_ground_item_delayed_remove(&GroundItem::new_6(&player.get_world(), gem_id, obj.get_x(), obj.get_y(), 1, player), 640 * 8);
                    }
                    Functions::mes(&arr!([cat!("A barely visible ", gem, " becomes clear again, spinning above the rock.")]));
                    Functions::delay_1(2).await;
                    Functions::mes(&arr!([s("And then fades again...")]));
                    Functions::delay_1(2).await;
                }
            } else if obj.get_id() == LegendsQuestGameObjects::HALF_BURIED_REMAINS {
                Functions::mes(&arr!([s("It looks as if some poor unfortunate soul died here.")]));
                Functions::delay_1(3).await;
            } else if obj.get_id() == LegendsQuestGameObjects::HEAVY_METAL_GATE {
                if command.equals_ignore_case(&s("look")) {
                    Functions::mes(&arr!([s("This huge metal gate bars the way further...")]));
                    Functions::delay_1(2).await;
                    Functions::mes(&arr!([s("There is an intense and unpleasant feeling from this place.")]));
                    Functions::delay_1(2).await;
                    player.message(&s("And you can see why, shadowy flying creatures seem to hover in the still dark air."));
                } else if command.equals_ignore_case(&s("push")) {
                    Functions::mes(&arr!([s("You push the gates...they're very stiff...")]));
                    Functions::delay_1(2).await;
                    Functions::mes(&arr!([s("They won't budge with a normal push.")]));
                    Functions::delay_1(2).await;
                    Functions::mes(&arr!([s("Do you want to try to force them open with brute strength?")]));
                    Functions::delay_1(2).await;
                    let menu: i32 = Functions::multi(player, &arr!([s("Yes, I'm very strong, I'll force them open."), s("No, I'm having second thoughts.")])).await;
                    if menu == 0 {
                        if Functions::get_current_level(player, Skill::STRENGTH().get().id().unwrap()) < 50 {
                            player.message(&s("You need a Strength of at least 50 to affect these gates."));
                            return;
                        }
                        Functions::mes(&arr!([s("You ripple your muscles...preparing too exert yourself...")]));
                        Functions::delay_1(2).await;
                        Functions::say_3(player, &null(), &arr!([s("Hup!")])).await;
                        Functions::mes(&arr!([s("You brace yourself against the doors...")]));
                        Functions::delay_1(2).await;
                        Functions::say_3(player, &null(), &arr!([s("Urghhhhh!")])).await;
                        Functions::mes(&arr!([s("You start to force against the gate..")]));
                        Functions::delay_1(2).await;
                        Functions::say_3(player, &null(), &arr!([s("Arghhhhhhh!")])).await;
                        Functions::mes(&arr!([s("You push and push,")]));
                        Functions::delay_1(2).await;
                        Functions::say_3(player, &null(), &arr!([s("Shhhhhhhshshehshsh")])).await;
                        if Formulae::fail_calculation(player, Skill::STRENGTH().get().id().unwrap(), 50) {
                            Functions::mes(&arr!([s("You just manage to force the gates open slightly, ")]));
                            Functions::delay_1(2).await;
                            Functions::mes(&arr!([s("just enough to force yourself through.")]));
                            Functions::delay_1(2).await;
                            Functions::changeloc_3(obj, 640 * 3, 181);
                            if player.get_y() <= 3717 {
                                player.teleport(441, 3719);
                            } else {
                                player.teleport(441, 3717);
                            }
                        } else {
                            Functions::mes(&arr!([s("but run out of steam before you're able to force the gates open.")]));
                            Functions::delay_1(2).await;
                            player.message(&s("The effort of trying to force the gates reduces your strength temporarily"));
                            player.get_skills().decrement_level(Skill::STRENGTH().get().id().unwrap());
                        }
                    } else if menu == 1 {
                        player.message(&s("You decide against forcing the gates."));
                    }
                }
            } else if Functions::in_array(obj.get_id(), &LegendsQuestGameObjects::SMASH_BOULDERS().get()) {
                if player.get_carried_items().has_catalog_id_2(Mining::get_axe(player), &Optional::of(&Some(false))) {
                    if Functions::get_current_level(player, Skill::MINING().get().id().unwrap()) < 52 {
                        if player.get_y() < 3707 {
                            player.message(&s("You need a mining ability of at least 52 to affect these boulders."));
                            return;
                        } else {
                            Functions::mes(&arr!([s("You could be stuck here for ages until your mining ability returns.")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("Would you like to try to climb out?")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("It looks rough going, but at least you won't be stuck here for ages.")]));
                            Functions::delay_1(3).await;
                            let outmenu: i32 = Functions::multi(player, &arr!([s("Yes, I'll climb out."), s("No, I'll stay here a while.")])).await;
                            if outmenu == 0 {
                                while player.get_y() > 3707 {
                                    player.damage(2);
                                    player.teleport(player.get_x(), player.get_y() - 3);
                                    Functions::delay_1(3).await;
                                }
                                player.damage(1);
                                player.teleport(442, 3703);
                            } else if outmenu == 1 {
                                Functions::mes(&arr!([s("You decide to stay where you are.")]));
                                Functions::delay_1(3).await;
                            }
                        }
                    }
                    if Formulae::fail_calculation(player, Skill::MINING().get().id().unwrap(), 50) {
                        Functions::mes(&arr!([s("You take a good swing at the rock with your pick...")]));
                        Functions::delay_1(2).await;
                        Functions::changeloc_3(obj, 640 * 3, 1143);
                        if obj.get_id() == LegendsQuestGameObjects::SMASH_BOULDERS().get().at(0) && player.get_y() <= 3704 {
                            player.teleport(441, 3707);
                        } else if obj.get_id() == LegendsQuestGameObjects::SMASH_BOULDERS().get().at(0) && player.get_y() >= 3707 {
                            player.teleport(442, 3704);
                        } else if obj.get_id() == LegendsQuestGameObjects::SMASH_BOULDERS().get().at(1) && player.get_y() <= 3708 {
                            player.teleport(441, 3711);
                        } else if obj.get_id() == LegendsQuestGameObjects::SMASH_BOULDERS().get().at(1) && player.get_y() >= 3711 {
                            player.teleport(441, 3708);
                        } else if obj.get_id() == LegendsQuestGameObjects::SMASH_BOULDERS().get().at(2) && player.get_y() <= 3712 {
                            player.teleport(441, 3715);
                        } else if obj.get_id() == LegendsQuestGameObjects::SMASH_BOULDERS().get().at(2) && player.get_y() >= 3715 {
                            player.teleport(441, 3712);
                        }
                        Functions::mes(&arr!([s("...and smash it into smaller pieces.")]));
                        Functions::delay_1(3).await;
                        player.message(&s("Another large rock falls down replacing the one that you smashed."));
                    } else {
                        player.message(&s("You fail to make a mark on the rocks."));
                        player.message(&s("You miss hit the rock and the vibration shakes your bones."));
                        player.message(&s("Your mining ability suffers..."));
                        player.get_skills().decrement_level(Skill::MINING().get().id().unwrap());
                    }
                } else {
                    Functions::mes(&arr!([s("You'll need a pickaxe to smash your way through these boulders.")]));
                    Functions::delay_1(3).await;
                }
            } else if obj.get_id() == LegendsQuestGameObjects::CAVE_ANCIENT_WOODEN_DOORS {
                if command.equals_ignore_case(&s("open")) {
                    if player.get_y() >= 3703 {
                        Functions::mes(&arr!([s("You push the doors open and walk through.")]));
                        Functions::delay_1(2).await;
                        Functions::changeloc_3(obj, 640 * 3, 497);
                        player.teleport(442, 3701);
                        Functions::delay_1(3).await;
                        player.message(&s("The doors make a satisfying 'CLICK' sound as they close."));
                    } else {
                        Functions::mes(&arr!([s("You push on the doors...they're really shut..")]));
                        Functions::delay_1(2).await;
                        Functions::mes(&arr!([s("It looks as if they have a huge lock on it...")]));
                        Functions::delay_1(2).await;
                        player.message(&s("Although ancient, it looks very sophisticated..."));
                    }
                } else if command.equals_ignore_case(&s("pick lock")) {
                    if player.get_y() >= 3703 {
                        Functions::mes(&arr!([s("You see a lever which you pull on to open the door.")]));
                        Functions::delay_1(2).await;
                        Functions::changeloc_3(obj, 640 * 3, 497);
                        player.teleport(442, 3701);
                        Functions::mes(&arr!([s("You walk through the door.")]));
                        Functions::delay_1(2).await;
                        player.message(&s("The doors make a satisfying 'CLICK' sound as they close."));
                    } else {
                        if Functions::get_current_level(player, Skill::THIEVING().get().id().unwrap()) < 50 {
                            player.message(&s("You need a thieving level of at least 50 to attempt this."));
                            return;
                        }
                        if player.get_carried_items().has_catalog_id_2(ItemId::LOCKPICK.id(), &Optional::of(&Some(false))) {
                            Functions::mes(&arr!([s("You attempt to pick the lock..")]));
                            Functions::delay_1(2).await;
                            player.message(&s("It looks very sophisticated ..."));
                            Functions::say_3(player, &null(), &arr!([s("Hmmm, interesting...")])).await;
                            Functions::delay_1(2).await;
                            player.message(&s("You carefully insert your lockpick into the lock."));
                            Functions::say_3(player, &null(), &arr!([s("This will be a challenge...")])).await;
                            Functions::delay_1(2).await;
                            player.message(&s("You feel for the pins and levers in the mechanism."));
                            Functions::say_3(player, &null(), &arr!([s("Easy does it....")])).await;
                            Functions::delay_1(2).await;
                            if Thieving::succeed_pick_lock_thieving(player, 50) {
                                Functions::mes(&arr!([s("@gre@'CLICK'")]));
                                Functions::delay_1(2).await;
                                Functions::say_3(player, &null(), &arr!([s("Easy as pie...")])).await;
                                Functions::delay_1(2).await;
                                Functions::mes(&arr!([s("You tumble the lock mechanism and the door opens easily.")]));
                                Functions::delay_1(2).await;
                                player.inc_exp(Skill::THIEVING().get().id().unwrap(), 100, true);
                                Functions::changeloc_3(obj, 640 * 3, 497);
                                player.teleport(441, 3703);
                            } else {
                                player.message(&s("...but you don't manage to pick the lock."));
                            }
                        } else {
                            Functions::mes(&arr!([s("The mechanism for this lock looks very sophisticated...")]));
                            Functions::delay_1(2).await;
                            player.message(&s("you're unable to affect the lock without the proper tool.."));
                        }
                    }
                }
            } else if obj.get_id() == LegendsQuestGameObjects::CRUDE_DESK {
                if player.get_carried_items().has_catalog_id_2(ItemId::SHAMANS_TOME.id(), &Optional::<Option<bool>>::empty()) {
                    Functions::mes(&arr!([s("You search the desk ...")]));
                    Functions::delay_1(2).await;
                    player.message(&s("...but find nothing."));
                } else {
                    Functions::mes(&arr!([s("You search the desk ...")]));
                    Functions::delay_1(3).await;
                    Functions::give(player, ItemId::SHAMANS_TOME.id(), 1);
                    player.message(&s("You find a book...it looks like an ancient tome..."));
                }
            } else if obj.get_id() == LegendsQuestGameObjects::BOOKCASE {
                Functions::mes(&arr!([s("You search the bookcase...")]));
                Functions::delay_1(2).await;
                Functions::mes(&arr!([s("And find a large gaping hole at the back.")]));
                Functions::delay_1(2).await;
                player.message(&s("Would you like to climb through the hole?"));
                let menu: i32 = Functions::multi(player, &arr!([s("Yes, I'll climb through the hole."), s("No, I'll stay here.")])).await;
                if menu == 0 {
                    Functions::mes(&arr!([s("You climb through the hole in the wall..")]));
                    Functions::delay_1(2).await;
                    Functions::mes(&arr!([s("It's very narrow and you have to contort your body a lot.")]));
                    Functions::delay_1(2).await;
                    Functions::mes(&arr!([s("After some time, you  manage to wriggle out of a small cavern...")]));
                    Functions::delay_1(2).await;
                    player.teleport(444, 3699);
                } else if menu == 1 {
                    player.message(&s("You decide to stay where you are."));
                }
            } else if obj.get_id() == LegendsQuestGameObjects::TABLE {
                player.message(&s("You start searching the table..."));
                if player.get_carried_items().has_catalog_id_2(ItemId::SCRAWLED_NOTES.id(), &Optional::<Option<bool>>::empty()) {
                    player.message(&s("You cannot find anything else in here."));
                } else {
                    Functions::delay_1(2).await;
                    Functions::give(player, ItemId::SCRAWLED_NOTES.id(), 1);
                    Functions::mes(&arr!([s("You find a scrap of paper with nonesense written on it.")]));
                    Functions::delay_1(2).await;
                }
            } else if obj.get_id() == LegendsQuestGameObjects::CRUDE_BED && command.equals_ignore_case(&s("search")) {
                player.message(&s("You search the flea infested rags.."));
                if player.get_carried_items().has_catalog_id_2(ItemId::SCATCHED_NOTES.id(), &Optional::<Option<bool>>::empty()) {
                    player.message(&s("You cannot find anything else in here."));
                } else {
                    Functions::delay_1(2).await;
                    Functions::give(player, ItemId::SCATCHED_NOTES.id(), 1);
                    Functions::mes(&arr!([s("You find a scrap of paper with spidery writing on it.")]));
                    Functions::delay_1(2).await;
                }
            } else if obj.get_id() == LegendsQuestGameObjects::CRATE {
                player.message(&s("You search the crate."));
                if player.get_carried_items().has_catalog_id_2(ItemId::SCRIBBLED_NOTES.id(), &Optional::<Option<bool>>::empty()) {
                    player.message(&s("You cannot find anything else in here."));
                } else {
                    Functions::delay_1(2).await;
                    Functions::give(player, ItemId::SCRIBBLED_NOTES.id(), 1);
                    Functions::mes(&arr!([s("After some time you find a scrumpled up piece of paper.")]));
                    Functions::delay_1(2).await;
                    player.message(&s("It looks like rubbish..."));
                }
            } else if obj.get_id() == LegendsQuestGameObjects::CAVE_ENTRANCE_FROM_BOULDERS {
                Functions::mes(&arr!([s("You see a small cave entrance.")]));
                Functions::delay_1(2).await;
                Functions::mes(&arr!([s("Would you like to climb into it?")]));
                Functions::delay_1(2).await;
                let menu: i32 = Functions::multi(player, &arr!([s("Yes, I'll climb into it."), s("No, I'll stay where I am.")])).await;
                if menu == 0 {
                    player.message(&s("You clamber into the small cave..."));
                    player.teleport(452, 3702);
                } else if menu == 1 {
                    player.message(&s("You decide against climbing into the small, uncomfortable looking tunnel."));
                }
            } else if obj.get_id() == LegendsQuestGameObjects::CAVE_ENTRANCE_LEAVE_DUNGEON {
                Functions::mes(&arr!([s("You crawl back out from the cavern...")]));
                Functions::delay_1(2).await;
                player.teleport(452, 874);
            } else if obj.get_id() == LegendsQuestGameObjects::SHALLOW_WATER {
                if player.get_quest_stage(ServerConstantsQuests::LEGENDS_QUEST) == 8 && player.get_y() >= 3723 && player.get_y() <= 3740 {
                    player.message(&s("A magical looking pool."));
                    return;
                }
                if player.get_quest_stage(ServerConstantsQuests::LEGENDS_QUEST) >= 5 || player.get_quest_stage(ServerConstantsQuests::LEGENDS_QUEST) == -1 {
                    player.message(&s("A disgusting sess pit of filth and stench..."));
                    return;
                }
                Functions::mes(&arr!([s("A bubbling brook with effervescent water...")]));
                Functions::delay().await;
            } else if obj.get_id() == LegendsQuestGameObjects::TALL_REEDS {
                Functions::mes(&arr!([s("These tall reeds look nice and long, ")]));
                Functions::delay_1(2).await;
                Functions::mes(&arr!([s("with a long tube for a stem.")]));
                Functions::delay_1(2).await;
                Functions::mes(&arr!([s("They reach all the way down to the water.")]));
                Functions::delay().await;
            } else if obj.get_id() == LegendsQuestGameObjects::ROCK {
                if player.get_cache().has_key(&s("legends_cavern")) || player.get_quest_stage(ServerConstantsQuests::LEGENDS_QUEST) >= 2 || player.get_quest_stage(ServerConstantsQuests::LEGENDS_QUEST) == -1 {
                    if player.get_quest_stage(ServerConstantsQuests::LEGENDS_QUEST) == 1 {
                        Functions::mes(&arr!([s("You see nothing significant...")]));
                        Functions::delay_1(2).await;
                        Functions::mes(&arr!([s("At first....")]));
                        Functions::delay_1(2).await;
                    }
                    Functions::mes(&arr!([s("You see that there is a small crevice that you may be able to crawl though.?")]));
                    Functions::delay_1(2).await;
                    Functions::mes(&arr!([s("Would you like to try to crawl through, it looks quite an enclosed area.")]));
                    Functions::delay_1(2).await;
                    let menu: i32 = Functions::multi(player, &arr!([s("Yes, I'll crawl through, I'm very athletic."), s("No, I'm pretty scared of enclosed areas.")])).await;
                    if menu == 0 {
                        if Functions::get_current_level(player, Skill::AGILITY().get().id().unwrap()) < 50 {
                            player.message(&s("You need an agility of 50 to even attempt this."));
                            return;
                        }
                        Functions::mes(&arr!([s("You try to crawl through...")]));
                        Functions::delay_1(2).await;
                        Functions::mes(&arr!([s("You contort your body to fit the crevice.")]));
                        Functions::delay_1(2).await;
                        if Formulae::fail_calculation(player, Skill::AGILITY().get().id().unwrap(), 50) {
                            Functions::mes(&arr!([s("You adroitely squeeze serpent like into the crevice.")]));
                            Functions::delay_1(2).await;
                            Functions::mes(&arr!([s("You find a small narrow tunnel that goes for some distance.")]));
                            Functions::delay_1(2).await;
                            Functions::mes(&arr!([s("After some time, you find a small cave opening...and walk through.")]));
                            Functions::delay_1(2).await;
                            player.teleport(461, 3700);
                            if player.get_cache().has_key(&s("legends_cavern")) {
                                player.get_cache().remove(&s("legends_cavern"));
                                player.update_quest_stage(ServerConstantsQuests::LEGENDS_QUEST, 2);
                            }
                        } else {
                            Functions::mes(&arr!([s("You get cramped into a tiny space and start to suffocate.")]));
                            Functions::delay_1(5).await;
                            Functions::mes(&arr!([s("You wriggle and wriggle but you cannot get out..")]));
                            Functions::delay_1(5).await;
                            Functions::mes(&arr!([s("Eventually you manage to break free.")]));
                            Functions::delay_1(2).await;
                            Functions::mes(&arr!([s("But you scrape yourself very badly as your force your way out.")]));
                            Functions::delay_1(2).await;
                            Functions::mes(&arr!([s("And you're totally exhausted from the experience.")]));
                            Functions::delay_1(2).await;
                            player.damage(5);
                        }
                    } else if menu == 1 {
                        Functions::mes(&arr!([s("You decide against forcing yourself into the tiny crevice..")]));
                        Functions::delay_1(2).await;
                        Functions::mes(&arr!([s("And realise that you have much better things to do..")]));
                        Functions::delay_1(2).await;
                        Functions::mes(&arr!([s("Like visit Inn's and mine ore...")]));
                        Functions::delay_1(2).await;
                    }
                } else {
                    player.message(&s("You see nothing significant."));
                }
            } else if obj.get_id() == LegendsQuestGameObjects::TOTEM_POLE {
                if player.get_quest_stage(ServerConstantsQuests::LEGENDS_QUEST) >= 10 || player.get_quest_stage(ServerConstantsQuests::LEGENDS_QUEST) == -1 {
                    Functions::changeloc_3(obj, 640 * 16, 1170);
                    Functions::mes(&arr!([s("This totem pole is truly awe inspiring.")]));
                    Functions::delay_1(2).await;
                    Functions::mes(&arr!([s("It depicts powerful Karamja jungle animals.")]));
                    Functions::delay_1(2).await;
                    Functions::mes(&arr!([s("It is very well carved and brings a sense of power ")]));
                    Functions::delay_1(2).await;
                    Functions::mes(&arr!([s("and spiritual fullfilment to anyone who looks at it.")]));
                    Functions::delay_1(2).await;
                    return;
                }
                if player.get_quest_stage(ServerConstantsQuests::LEGENDS_QUEST) == 9 {
                    self.replace_totem_pole(player, obj, false).await;
                    return;
                }
                Functions::mes(&arr!([s("This totem pole looks very corrupted,")]));
                Functions::delay_1(2).await;
                Functions::mes(&arr!([s("there is a darkness about it that seems quite unnatural.")]));
                Functions::delay_1(2).await;
                Functions::mes(&arr!([s("You don't like to look at it for too long.")]));
                Functions::delay_1(2).await;
            } else if obj.get_id() == LegendsQuestGameObjects::TOTEM_POLE + 1 {
                if player.get_quest_stage(ServerConstantsQuests::LEGENDS_QUEST) >= 10 || player.get_quest_stage(ServerConstantsQuests::LEGENDS_QUEST) == -1 {
                    Functions::mes(&arr!([s("This totem pole is truly awe inspiring.")]));
                    Functions::delay_1(2).await;
                    Functions::mes(&arr!([s("It depicts powerful Karamja jungle animals.")]));
                    Functions::delay_1(2).await;
                    Functions::mes(&arr!([s("It is very well carved and brings a sense of power ")]));
                    Functions::delay_1(2).await;
                    Functions::mes(&arr!([s("and spiritual fullfilment to anyone who looks at it.")]));
                    Functions::delay_1(2).await;
                    return;
                }
                if player.get_quest_stage(ServerConstantsQuests::LEGENDS_QUEST) == 9 {
                    self.replace_totem_pole(player, obj, false).await;
                    return;
                }
                Functions::changeloc(obj, &GameObject::new_5(&obj.get_world(), &obj.get_location(), LegendsQuestGameObjects::TOTEM_POLE, obj.get_direction(), obj.get_type()));
                Functions::mes(&arr!([s("This totem pole looks very corrupted,")]));
                Functions::delay_1(2).await;
                Functions::mes(&arr!([s("there is a darkness about it that seems quite unnatural.")]));
                Functions::delay_1(2).await;
                Functions::mes(&arr!([s("You don't like to look at it for too long.")]));
                Functions::delay_1(2).await;
            } else if obj.get_id() == LegendsQuestGameObjects::GRAND_VIZIERS_DESK {
                player.message(&s("You rap loudly on the desk."));
                let radimus: Npc = Functions::ifnearvisnpc(player, NpcId::SIR_RADIMUS_ERKLE_HOUSE.id(), 6);
                if !radimus.is_null() {
                    radimus.teleport(517, 545);
                    Functions::npc_walk_from_player(player, &radimus);
                    radimus.initialize_talk_script(player);
                } else {
                    player.message(&s("Sir Radimus Erkle is currently busy at the moment."));
                }
            } else if obj.get_id() == LegendsQuestGameObjects::LEGENDS_CUPBOARD {
                if player.get_quest_stage(ServerConstantsQuests::LEGENDS_QUEST) >= 1 || player.get_quest_stage(ServerConstantsQuests::LEGENDS_QUEST) == -1 {
                    if player.get_carried_items().has_catalog_id_2(ItemId::MACHETTE.id(), &Optional::of(&Some(false))) {
                        player.message(&s("The cupboard is empty."));
                    } else {
                        Functions::mes(&arr!([s("You open the cupboard and find a machette.")]));
                        Functions::delay_1(2).await;
                        Functions::mes(&arr!([s("You take it out and add it to your inventory.")]));
                        Functions::delay_1(2).await;
                        Functions::give(player, ItemId::MACHETTE.id(), 1);
                    }
                } else {
                    player.message(&s("@gre@Sir Radimus Erkle: You're not authorised to open that cupboard."));
                }
            } else if obj.get_id() == LegendsQuestGameObjects::CRAFTED_TOTEM_POLE {
                if obj.get_owner().equals(&player.get_username()) {
                    Functions::mes(&arr!([s("This totem pole looks very heavy...")]));
                    Functions::delay_1(2).await;
                    Functions::changeloc(obj, &GameObject::new_5(&obj.get_world(), &obj.get_location(), LegendsQuestGameObjects::FERTILE_EARTH, obj.get_direction(), obj.get_type()));
                    Functions::give(player, ItemId::TOTEM_POLE.id(), 1);
                    if !player.get_cache().has_key(&s("crafted_totem_pole")) {
                        player.get_cache().store(&s("crafted_totem_pole"), Some(true));
                    }
                    player.message(&s("Carrying this totem pole saps your strength..."));
                    player.get_skills().set_level(Skill::STRENGTH().get().id().unwrap(), ((player.get_skills().get_level(Skill::STRENGTH().get().id().unwrap()) as f64) * 0.9) as i32);
                } else {
                    player.message(&s("This is not your totem pole to carry."));
                }
            }
        })
    }
    pub fn block_use_loc(&self, player: &Player, obj: &GameObject, item: &Item) -> bool {
        return item.get_catalog_id() == ItemId::MACHETTE.id() && obj.get_id() == LegendsQuestGameObjects::TALL_REEDS || item.get_catalog_id() == ItemId::CUT_REED_PLANT.id() && obj.get_id() == LegendsQuestGameObjects::SHALLOW_WATER || item.get_catalog_id() == ItemId::BLESSED_GOLDEN_BOWL.id() && obj.get_id() == LegendsQuestGameObjects::SHALLOW_WATER || obj.get_id() == LegendsQuestGameObjects::CARVED_ROCK || obj.get_id() == LegendsQuestGameObjects::WOODEN_BEAM && item.get_catalog_id() == ItemId::ROPE.id() || obj.get_id() == LegendsQuestGameObjects::ANCIENT_LAVA_FURNACE || obj.get_id() == LegendsQuestGameObjects::RED_EYE_ROCK && item.get_catalog_id() == ItemId::A_RED_CRYSTAL.id() || obj.get_id() == LegendsQuestGameObjects::CAVERNOUS_OPENING && item.get_catalog_id() == ItemId::A_GLOWING_RED_CRYSTAL.id() || obj.get_id() == LegendsQuestGameObjects::FERTILE_EARTH && item.get_catalog_id() == ItemId::YOMMI_TREE_SEED.id() || obj.get_id() == LegendsQuestGameObjects::FERTILE_EARTH && item.get_catalog_id() == ItemId::GERMINATED_YOMMI_TREE_SEED.id() || obj.get_id() == LegendsQuestGameObjects::YOMMI_TREE && item.get_catalog_id() == ItemId::BLESSED_GOLDEN_BOWL_WITH_PURE_WATER.id() || Functions::in_array_object_objects(&obj.get_id().obj(), &arr!([LegendsQuestGameObjects::DEAD_YOMMI_TREE.obj(), LegendsQuestGameObjects::ROTTEN_YOMMI_TREE.obj(), LegendsQuestGameObjects::GROWN_YOMMI_TREE.obj(), LegendsQuestGameObjects::CHOPPED_YOMMI_TREE.obj(), LegendsQuestGameObjects::TRIMMED_YOMMI_TREE.obj()])) && item.get_catalog_id() == ItemId::RUNE_AXE.id() || obj.get_id() == LegendsQuestGameObjects::TOTEM_POLE && item.get_catalog_id() == ItemId::TOTEM_POLE.id();
    }
    pub fn on_use_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == LegendsQuestGameObjects::TOTEM_POLE && item.get_catalog_id() == ItemId::TOTEM_POLE.id() {
                if player.get_quest_stage(ServerConstantsQuests::LEGENDS_QUEST) >= 10 || player.get_quest_stage(ServerConstantsQuests::LEGENDS_QUEST) == -1 {
                    Functions::mes(&arr!([s("You have already replaced the evil totem pole with your own.")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("You feel a great sense of accomplishment")]));
                    Functions::delay_1(3).await;
                    return;
                }
                if player.get_quest_stage(ServerConstantsQuests::LEGENDS_QUEST) == 9 {
                    self.replace_totem_pole(player, obj, true).await;
                    return;
                }
                if player.get_quest_stage(ServerConstantsQuests::LEGENDS_QUEST) == 8 {
                    if player.get_cache().has_key(&s("killed_viyeldi")) && !player.get_cache().has_key(&s("viyeldi_companions")) {
                        player.get_cache().set(&s("viyeldi_companions"), 1);
                    }
                    Functions::mes(&arr!([s("You attempt to replace the evil totem pole.")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("A black cloud emanates from the evil totem pole.")]));
                    Functions::delay_1(3).await;
                    player.message(&s("It slowly forms into the dread demon Nezikchened..."));
                    LegendsQuestNezikchened::demon_fight(player).await;
                }
            } else if obj.get_id() == LegendsQuestGameObjects::TRIMMED_YOMMI_TREE && item.get_catalog_id() == ItemId::RUNE_AXE.id() {
                if obj.get_owner().equals(&player.get_username()) {
                    let object_x: i32 = obj.get_x();
                    let object_y: i32 = obj.get_y();
                    Functions::mes(&arr!([s("You craft a totem pole out of the Yommi tree.")]));
                    Functions::delay_1(2).await;
                    Functions::changeloc(obj, &GameObject::new_world_point_int_int_int_string(&obj.get_world(), &obj.get_location(), LegendsQuestGameObjects::CRAFTED_TOTEM_POLE, obj.get_direction(), obj.get_type(), &player.get_username()));
                    obj.get_world().get_server().get_game_event_handler().add(&LegendsQuestGameObjectsSingleEvent1::new(self, player, object_x, object_y, obj, &obj.get_world(), &null(), 60000, &s("Legends Quest Craft Totem Pole")));
                } else {
                    player.message(&s("This is not your Yommi Tree."));
                }
            } else if obj.get_id() == LegendsQuestGameObjects::CHOPPED_YOMMI_TREE && item.get_catalog_id() == ItemId::RUNE_AXE.id() {
                if obj.get_owner().equals(&player.get_username()) {
                    let object_x: i32 = obj.get_x();
                    let object_y: i32 = obj.get_y();
                    Functions::mes(&arr!([s("You professionally wield your Rune Axe...")]));
                    Functions::delay_1(2).await;
                    Functions::mes(&arr!([s("As you trim the branches from the Yommi tree.")]));
                    Functions::delay_1(2).await;
                    Functions::changeloc(obj, &GameObject::new_world_point_int_int_int_string(&obj.get_world(), &obj.get_location(), LegendsQuestGameObjects::TRIMMED_YOMMI_TREE, obj.get_direction(), obj.get_type(), &player.get_username()));
                    obj.get_world().get_server().get_game_event_handler().add(&LegendsQuestGameObjectsSingleEvent2::new(self, player, object_x, object_y, obj, &obj.get_world(), &null(), 60000, &s("Legend Quest Trim Yommi Tree")));
                } else {
                    player.message(&s("This is not your Yommi Tree."));
                }
            } else if obj.get_id() == LegendsQuestGameObjects::GROWN_YOMMI_TREE && item.get_catalog_id() == ItemId::RUNE_AXE.id() {
                if obj.get_owner().equals(&player.get_username()) {
                    let object_x: i32 = obj.get_x();
                    let object_y: i32 = obj.get_y();
                    Functions::mes(&arr!([s("You wield the Rune Axe and prepare to chop the Yommi tree.")]));
                    Functions::delay_1(2).await;
                    Functions::changeloc(obj, &GameObject::new_world_point_int_int_int_string(&obj.get_world(), &obj.get_location(), LegendsQuestGameObjects::CHOPPED_YOMMI_TREE, obj.get_direction(), obj.get_type(), &player.get_username()));
                    obj.get_world().get_server().get_game_event_handler().add(&LegendsQuestGameObjectsSingleEvent3::new(self, player, object_x, object_y, obj, &obj.get_world(), &null(), 60000, &s("Legend Quest Chop Yommi Tree")));
                    Functions::mes(&arr!([s("You chop the Yommi tree down.")]));
                    Functions::delay_1(2).await;
                    Functions::mes(&arr!([s("Perhaps you should trim those branches ?")]));
                    Functions::delay_1(2).await;
                } else {
                    player.message(&s("This is not your Yommi Tree."));
                }
            } else if (obj.get_id() == LegendsQuestGameObjects::DEAD_YOMMI_TREE || obj.get_id() == LegendsQuestGameObjects::ROTTEN_YOMMI_TREE) && item.get_catalog_id() == ItemId::RUNE_AXE.id() {
                Functions::mes(&arr!([s("You chop the dead Yommi Tree down.")]));
                Functions::delay().await;
                Functions::mes(&arr!([s("You gain some logs..")]));
                Functions::delay_1(2).await;
                Functions::changeloc(obj, &GameObject::new_5(&obj.get_world(), &obj.get_location(), LegendsQuestGameObjects::FERTILE_EARTH, obj.get_direction(), obj.get_type()));
                Functions::give(player, ItemId::LOGS.id(), 1);
            } else if obj.get_id() == LegendsQuestGameObjects::YOMMI_TREE && item.get_catalog_id() == ItemId::BLESSED_GOLDEN_BOWL_WITH_PURE_WATER.id() {
                let object_x: i32 = obj.get_x();
                let object_y: i32 = obj.get_y();
                player.get_carried_items().remove(&Item::new(ItemId::BLESSED_GOLDEN_BOWL_WITH_PURE_WATER.id()));
                player.get_carried_items().get_inventory().add(&Item::new(ItemId::BLESSED_GOLDEN_BOWL.id()));
                Functions::display_teleport_bubble(player, obj.get_x(), obj.get_y(), true);
                Functions::mes(&arr!([s("You water the Yommi tree from the golden bowl...")]));
                Functions::delay_1(2).await;
                Functions::mes(&arr!([s("It grows at a remarkable rate.")]));
                Functions::delay_1(2).await;
                Functions::changeloc(obj, &GameObject::new_world_point_int_int_int_string(&obj.get_world(), &obj.get_location(), LegendsQuestGameObjects::GROWN_YOMMI_TREE, obj.get_direction(), obj.get_type(), &player.get_username()));
                obj.get_world().get_server().get_game_event_handler().add(&LegendsQuestGameObjectsSingleEvent4::new(self, player, object_x, object_y, obj, &obj.get_world(), &null(), 15000, &s("Legend Quest Water Yommi Tree")));
                Functions::mes(&arr!([s("Soon the tree stops growing...")]));
                Functions::delay_1(2).await;
                Functions::mes(&arr!([s("It looks tall enough now to make a good totem pole.")]));
                Functions::delay_1(2).await;
            } else if obj.get_id() == LegendsQuestGameObjects::FERTILE_EARTH && item.get_catalog_id() == ItemId::YOMMI_TREE_SEED.id() {
                player.message(&s("These seeds need to be germinated in pure water before they"));
                player.message(&s("can be planted in the fertile soil."));
            } else if obj.get_id() == LegendsQuestGameObjects::FERTILE_EARTH && item.get_catalog_id() == ItemId::GERMINATED_YOMMI_TREE_SEED.id() {
                if player.get_quest_stage(ServerConstantsQuests::LEGENDS_QUEST) != 8 || !player.get_carried_items().has_catalog_id_2(ItemId::BLESSED_GOLDEN_BOWL_WITH_PURE_WATER.id(), &Optional::of(&Some(false))) {
                    player.message(&s("You'll need some sacred water to feed "));
                    player.message(&s("the tree when it starts growing."));
                    return;
                }
                if !player.get_carried_items().has_catalog_id_2(ItemId::RUNE_AXE.id(), &Optional::of(&Some(false))) {
                    player.message(&s("You'll need a very tough, very sharp axe to"));
                    player.message(&s("fell the tree once it is grown."));
                    return;
                }
                if Functions::get_current_level(player, Skill::WOODCUTTING().get().id().unwrap()) < 50 {
                    player.message(&s("You need an woodcut level of 50 to"));
                    player.message(&s("fell the tree once it is grown."));
                    return;
                }
                if Functions::get_current_level(player, Skill::HERBLAW().get().id().unwrap()) < 45 {
                    player.message(&s("You need a herblaw skill of at least 45 to complete this task."));
                    return;
                }
                player.get_carried_items().remove(&Item::new(ItemId::GERMINATED_YOMMI_TREE_SEED.id()));
                if DataConversions::random(0, 1) != 1 {
                    let object_x: i32 = obj.get_x();
                    let object_y: i32 = obj.get_y();
                    Functions::changeloc(obj, &GameObject::new_5(&obj.get_world(), &obj.get_location(), LegendsQuestGameObjects::BABY_YOMMI_TREE, obj.get_direction(), obj.get_type()));
                    Functions::mes(&arr!([s("You bury the Germinated Yommi tree seed in the fertile earth...")]));
                    Functions::delay_1(2).await;
                    Functions::mes(&arr!([s("You start to see something growing.")]));
                    Functions::delay_1(2).await;
                    Functions::changeloc(obj, &GameObject::new_5(&obj.get_world(), &obj.get_location(), LegendsQuestGameObjects::YOMMI_TREE, obj.get_direction(), obj.get_type()));
                    obj.get_world().get_server().get_game_event_handler().add(&LegendsQuestGameObjectsSingleEvent5::new(self, player, object_x, object_y, obj, &obj.get_world(), &null(), 15000, &s("Legends Quest Grow Yommi Tree")));
                    player.message(&s("The plant grows at a remarkable rate."));
                    player.message(&s("It looks as if the tree needs to be watered..."));
                } else {
                    player.message(&s("You planted the seed incorrectly, it withers and dies."));
                }
            } else if obj.get_id() == LegendsQuestGameObjects::CAVERNOUS_OPENING && item.get_catalog_id() == ItemId::A_GLOWING_RED_CRYSTAL.id() {
                Functions::mes(&arr!([s("You carefully place the glowing heart shaped crystal into ")]));
                Functions::delay_1(2).await;
                Functions::mes(&arr!([s("the depression, it slots in perfectly and glows even brighter.")]));
                Functions::delay_1(2).await;
                Functions::mes(&arr!([s("You hear a snapping sound coming from in front of the cave.")]));
                Functions::delay_1(2).await;
                player.get_carried_items().remove(&Item::new(item.get_catalog_id()));
                if !player.get_cache().has_key(&s("cavernous_opening")) {
                    player.get_cache().store(&s("cavernous_opening"), Some(true));
                }
            } else if obj.get_id() == LegendsQuestGameObjects::RED_EYE_ROCK && item.get_catalog_id() == ItemId::A_RED_CRYSTAL.id() {
                Functions::mes(&arr!([s("You carefully place the Dragon Crystal on the rock.")]));
                Functions::delay_1(2).await;
                Functions::mes(&arr!([s("The rocks seem to vibrate and hum and the crystal starts to glow.")]));
                Functions::delay_1(2).await;
                player.message(&s("The vibration in the area diminishes, but the crystal continues to glow."));
                player.get_carried_items().remove(&Item::new(ItemId::A_RED_CRYSTAL.id()));
                player.get_carried_items().get_inventory().add(&Item::new(ItemId::A_GLOWING_RED_CRYSTAL.id()));
            } else if obj.get_id() == LegendsQuestGameObjects::ANCIENT_LAVA_FURNACE {
                match ItemId::get_by_id(Some(item.get_catalog_id())).checked() {
                    ItemId::A_CHUNK_OF_CRYSTAL | ItemId::A_LUMP_OF_CRYSTAL | ItemId::A_HUNK_OF_CRYSTAL => {
                        if Functions::get_current_level(player, Skill::CRAFTING().get().id().unwrap()) < 50 {
                            player.message(&s("You need a crafting ability of at least 50 to perform this task."));
                            return;
                        }
                        if !player.get_cache().has_key(&item.get_def(&player.get_world()).get_name().to_lower_case().replace(&s(" "), &s("_"))) {
                            player.get_cache().store(&item.get_def(&player.get_world()).get_name().to_lower_case().replace(&s(" "), &s("_")), Some(true));
                            player.get_carried_items().remove(&Item::new(item.get_catalog_id()));
                            Functions::mes(&arr!([s("You carefully place the piece of crystal into ")]));
                            Functions::delay_1(2).await;
                            Functions::mes(&arr!([s("a specially shaped compartment in the furnace.")]));
                            Functions::delay_1(2).await;
                        }
                        if player.get_cache().has_key(&s("a_chunk_of_crystal")) && player.get_cache().has_key(&s("a_lump_of_crystal")) && player.get_cache().has_key(&s("a_hunk_of_crystal")) {
                            Functions::mes(&arr!([s("You place the final segment of the crystal together into the ")]));
                            Functions::delay_1(2).await;
                            Functions::mes(&arr!([s("strangely shaped compartment, all the pieces seem to fit...")]));
                            Functions::delay_1(2).await;
                            Functions::mes(&arr!([s("You use your crafting skill to control the furnace.")]));
                            Functions::delay_1(2).await;
                            Functions::mes(&arr!([s("The heat in the furnace slowly rises and soon fuses the parts together...")]));
                            Functions::delay_1(2).await;
                            Functions::mes(&arr!([s("As soon as the item cools, you pick it up...")]));
                            Functions::delay_1(2).await;
                            Functions::mes(&arr!([s("As the crystal touches your hands a voice inside of your head says..")]));
                            Functions::delay_1(2).await;
                            Functions::mes(&arr!([s("@gre@Voice in head: Bring life to the dragons eye.")]));
                            Functions::delay_1(2).await;
                            player.get_cache().remove(&s("a_chunk_of_crystal"));
                            player.get_cache().remove(&s("a_lump_of_crystal"));
                            player.get_cache().remove(&s("a_hunk_of_crystal"));
                            Functions::give(player, ItemId::A_RED_CRYSTAL.id(), 1);
                        } else {
                            Functions::mes(&arr!([s("The compartment in the furnace isn't full yet.")]));
                            Functions::delay_1(2).await;
                            Functions::mes(&arr!([s("It looks like you need more pieces of crystal.")]));
                            Functions::delay().await;
                        }
                    }
                    _ => {
                        player.message(&s("Nothing interesting happens"));
                    }
                }
            } else if obj.get_id() == LegendsQuestGameObjects::WOODEN_BEAM && item.get_catalog_id() == ItemId::ROPE.id() {
                player.message(&s("You throw one end of the rope around the beam."));
                player.get_carried_items().remove(&Item::new(ItemId::ROPE.id()));
                Functions::changeloc_3(obj, 640 * 8, LegendsQuestGameObjects::WOODEN_BEAM + 1);
                if !player.get_cache().has_key(&s("legends_wooden_beam")) {
                    player.get_cache().store(&s("legends_wooden_beam"), Some(true));
                }
            } else if obj.get_id() == LegendsQuestGameObjects::CARVED_ROCK {
                match ItemId::get_by_id(Some(item.get_catalog_id())).checked() {
                    ItemId::SAPPHIRE | ItemId::EMERALD | ItemId::RUBY | ItemId::DIAMOND | ItemId::OPAL | ItemId::JADE | ItemId::RED_TOPAZ => {
                        let mut attachment_mode: i32 = -1;
                        let mut already_attached: bool = false;
                        if item.get_catalog_id() == ItemId::OPAL.id() && obj.get_x() == 471 && obj.get_y() == 3722 {
                            attachment_mode = 1;
                        } else if item.get_catalog_id() == ItemId::EMERALD.id() && obj.get_x() == 474 && obj.get_y() == 3730 {
                            attachment_mode = 2;
                        } else if item.get_catalog_id() == ItemId::RUBY.id() && obj.get_x() == 471 && obj.get_y() == 3734 {
                            attachment_mode = 3;
                        } else if item.get_catalog_id() == ItemId::DIAMOND.id() && obj.get_x() == 466 && obj.get_y() == 3739 {
                            attachment_mode = 4;
                        } else if item.get_catalog_id() == ItemId::SAPPHIRE.id() && obj.get_x() == 460 && obj.get_y() == 3737 {
                            attachment_mode = 5;
                        } else if item.get_catalog_id() == ItemId::RED_TOPAZ.id() && obj.get_x() == 464 && obj.get_y() == 3730 {
                            attachment_mode = 6;
                        } else if item.get_catalog_id() == ItemId::JADE.id() && obj.get_x() == 469 && obj.get_y() == 3728 {
                            attachment_mode = 7;
                        }
                        let prev_attach_mode: i32 = attachment_mode;
                        if player.get_cache().has_key(&cat!("legends_attach_", attachment_mode)) {
                            already_attached = true;
                            attachment_mode = -1;
                        }
                        if already_attached {
                            player.get_cache().set(&cat!("legends_attach_", prev_attach_mode), 2);
                            player.message(&cat!("You have already placed an ", item.get_def(&player.get_world()).get_name(), " above this rock."));
                            Functions::create_ground_item_delayed_remove(&GroundItem::new_6(&player.get_world(), item.get_catalog_id(), obj.get_x(), obj.get_y(), 1, player), 640 * 8);
                            Functions::mes(&arr!([cat!("A barely visible ", item.get_def(&player.get_world()).get_name(), " becomes clear again, spinning above the rock.")]));
                            Functions::delay_1(2).await;
                            player.message(&s("And then fades again..."));
                        } else {
                            if attachment_mode != -1 && !player.get_carried_items().has_catalog_id_2(ItemId::BOOKING_OF_BINDING.id(), &Optional::<Option<bool>>::empty()) {
                                player.get_carried_items().remove(&Item::new(item.get_catalog_id()));
                                player.message(&s("You carefully move the gem closer to the rock."));
                                player.message(&cat!("The ", item.get_def(&player.get_world()).get_name(), " glows and starts spinning as it hovers above the rock."));
                                Functions::create_ground_item_delayed_remove(&GroundItem::new_6(&player.get_world(), item.get_catalog_id(), obj.get_x(), obj.get_y(), 1, player), 640 * 8);
                                if !player.get_cache().has_key(&cat!("legends_attach_", attachment_mode)) {
                                    player.get_cache().set(&cat!("legends_attach_", attachment_mode), 1);
                                }
                                if player.get_cache().has_key(&s("legends_attach_1")) && player.get_cache().has_key(&s("legends_attach_2")) && player.get_cache().has_key(&s("legends_attach_3")) && player.get_cache().has_key(&s("legends_attach_4")) && player.get_cache().has_key(&s("legends_attach_5")) && player.get_cache().has_key(&s("legends_attach_6")) && player.get_cache().has_key(&s("legends_attach_7")) {
                                    Functions::mes(&arr!([s("Suddenly all the crystals begin to glow very brightly.")]));
                                    Functions::delay_1(2).await;
                                    Functions::mes(&arr!([s("The room is lit up with the bright light...")]));
                                    Functions::delay_1(2).await;
                                    Functions::mes(&arr!([s("Soon, the light from all the crystals converges into a point.")]));
                                    Functions::delay_1(2).await;
                                    Functions::mes(&arr!([s("And you see a strange book appear where the light is focused.")]));
                                    Functions::delay_1(2).await;
                                    Functions::mes(&arr!([s("You pick the book up and place it in your inventory.")]));
                                    Functions::delay_1(2).await;
                                    Functions::mes(&arr!([s("All the crystals disapear...and the light fades...")]));
                                    Functions::delay_1(2).await;
                                    Functions::give(player, ItemId::BOOKING_OF_BINDING.id(), 1);
                                    for i in 0..8 {
                                        if player.get_cache().has_key(&cat!("legends_attach_", i)) {
                                            player.get_cache().remove(&cat!("legends_attach_", i));
                                        }
                                    }
                                }
                            } else {
                                player.message(&s("You carefully move the gem closer to the rock."));
                                player.message(&s("but nothing happens..."));
                            }
                        }
                    }
                    _ => {
                        player.message(&s("Nothing interesting happens"));
                    }
                }
            } else if item.get_catalog_id() == ItemId::MACHETTE.id() && obj.get_id() == LegendsQuestGameObjects::TALL_REEDS {
                Functions::give(player, ItemId::CUT_REED_PLANT.id(), 1);
                Functions::mes(&arr!([s("You use your machette to cut down a tall reed.")]));
                Functions::delay_1(2).await;
                Functions::mes(&arr!([s("You cut it into a length of pipe.")]));
                Functions::delay_1(2).await;
            } else if item.get_catalog_id() == ItemId::BLESSED_GOLDEN_BOWL.id() {
                if player.get_quest_stage(ServerConstantsQuests::LEGENDS_QUEST) == 8 && player.get_y() >= 3723 && player.get_y() <= 3740 {
                    player.message(&s("You fill the bowl up with water.."));
                    player.get_carried_items().remove(&Item::new(ItemId::BLESSED_GOLDEN_BOWL.id()));
                    player.get_carried_items().get_inventory().add(&Item::new(ItemId::BLESSED_GOLDEN_BOWL_WITH_PURE_WATER.id()));
                    return;
                }
                Functions::mes(&arr!([s("The water is awkward to get to...")]));
                Functions::delay_1(2).await;
                Functions::mes(&arr!([s("The gap to the water is too narrow.")]));
                Functions::delay_1(2).await;
            } else if item.get_catalog_id() == ItemId::CUT_REED_PLANT.id() && obj.get_id() == LegendsQuestGameObjects::SHALLOW_WATER {
                if Functions::at_quest_stages(player, ServerConstantsQuests::LEGENDS_QUEST, &arr!([5, 6, 7])) {
                    Functions::mes(&arr!([s("It looks as if this pool has dried up...")]));
                    Functions::delay_1(2).await;
                    Functions::mes(&arr!([s("A thick black sludge has replaced the sparkling pure water...")]));
                    Functions::delay_1(2).await;
                    Functions::mes(&arr!([s("There is a disgusting stench of death that emanates from this area...")]));
                    Functions::delay_1(2).await;
                    Functions::mes(&arr!([s("Maybe Gujuo knows what's happened...")]));
                    Functions::delay_1(2).await;
                    if player.get_quest_stage(ServerConstantsQuests::LEGENDS_QUEST) == 5 {
                        player.update_quest_stage(ServerConstantsQuests::LEGENDS_QUEST, 6);
                    }
                    return;
                }
                if player.get_quest_stage(ServerConstantsQuests::LEGENDS_QUEST) >= 9 || player.get_quest_stage(ServerConstantsQuests::LEGENDS_QUEST) == -1 {
                    Functions::mes(&arr!([s("You use the cut reed plant to syphon some water from the pool.")]));
                    Functions::delay_1(2).await;
                    Functions::mes(&arr!([s("You take a refreshing drink from the pool.")]));
                    Functions::delay_1(2).await;
                    Functions::mes(&arr!([s("The cut reed is soaked through with water and is now all soggy.")]));
                    Functions::delay_1(2).await;
                    return;
                }
                let mut empty_id: i32 = -1;
                let mut refilled_id: i32 = -1;
                {
                    let mut i: i32 = 0;
                    while i < self.f().refillable.get().len() {
                        if player.get_carried_items().has_catalog_id_2(self.f().refillable.get().at(i), &Optional::of(&Some(false))) {
                            empty_id = self.f().refillable.get().at(i);
                            refilled_id = self.f().refilled.get().at(i);
                            break;
                        }
                        i += 1;
                    }
                }
                if empty_id != ItemId::NOTHING.id() {
                    Functions::mes(&arr!([s("You use the cut reed plant to syphon some water from the pool.")]));
                    Functions::delay_1(2).await;
                    if empty_id == ItemId::GOLDEN_BOWL.id() {
                        Functions::mes(&arr!([s("into your gold bowl.")]));
                        Functions::delay_1(2).await;
                        player.get_carried_items().remove(&Item::new(ItemId::GOLDEN_BOWL.id()));
                        player.get_carried_items().get_inventory().add(&Item::new(ItemId::GOLDEN_BOWL_WITH_PURE_WATER.id()));
                        Functions::mes(&arr!([s("The water doesn't seem to sparkle as much as it did in the pool.")]));
                        Functions::delay_1(2).await;
                    } else if empty_id == ItemId::BLESSED_GOLDEN_BOWL.id() {
                        Functions::mes(&arr!([s("into your blessed gold bowl.")]));
                        Functions::delay_1(2).await;
                        player.get_carried_items().remove(&Item::new(ItemId::BLESSED_GOLDEN_BOWL.id()));
                        player.get_carried_items().get_inventory().add(&Item::new(ItemId::BLESSED_GOLDEN_BOWL_WITH_PURE_WATER.id()));
                        Functions::mes(&arr!([s("The water seems to bubble and sparkle as if alive.")]));
                        Functions::delay_1(2).await;
                    } else {
                        Functions::mes(&arr!([cat!("You put some water in the ", player.get_world().get_server().get_entity_handler().get_item_def(empty_id).get_name().to_lower_case(), ".")]));
                        Functions::delay_1(2).await;
                        player.get_carried_items().remove(&Item::new(empty_id));
                        player.get_carried_items().get_inventory().add(&Item::new(refilled_id));
                    }
                    player.get_carried_items().remove(&Item::new(ItemId::CUT_REED_PLANT.id()));
                    Functions::mes(&arr!([s("The cut reed is soaked through with water and is now all soggy.")]));
                    Functions::delay().await;
                } else {
                    Functions::mes(&arr!([s("You start to syphon some water up the tube...")]));
                    Functions::delay_1(2).await;
                    Functions::mes(&arr!([s("But you have nothing to put the water in.")]));
                    Functions::delay().await;
                }
            }
        })
    }
    pub fn replace_totem_pole<'a>(&'a self, player: &'a Player, obj: &'a GameObject, called_gujuo: bool) -> Later<'a, ()> {
        Box::pin(async move {
            if player.get_carried_items().has_catalog_id_2(ItemId::TOTEM_POLE.id(), &Optional::of(&Some(false))) {
                if player.get_quest_stage(ServerConstantsQuests::LEGENDS_QUEST) == 9 {
                    player.update_quest_stage(ServerConstantsQuests::LEGENDS_QUEST, 10);
                }
                Functions::changeloc_3(obj, 640 * 16, 1170);
                player.get_carried_items().remove(&Item::new(ItemId::TOTEM_POLE.id()));
                Functions::mes(&arr!([s("You remove the evil totem pole.")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("And replace it with the one you carved yourself.")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("As you do so, you feel a lightness in the air,")]));
                Functions::delay_1(3).await;
                player.message(&s("almost as if the Kharazi jungle were sighing."));
                player.message(&s("Perhaps Gujuo would like to see the totem pole."));
                if called_gujuo {
                    let gujuo: Npc = Functions::addnpc_world_int_int_int_int(&obj.get_world(), NpcId::GUJUO.id(), player.get_x(), player.get_y(), TimeUnit::SECONDS.to_millis(150) as i32);
                    if !gujuo.is_null() {
                        gujuo.initialize_talk_script(player);
                    }
                }
            } else {
                player.message(&s("I shall replace it with the Totem pole"));
            }
        })
    }
    pub fn block_descend_beam_post_quest(&self, player: &Player) -> bool {
        return player.get_quest_stage(ServerConstantsQuests::LEGENDS_QUEST) == -1;
    }
}

class! {
    pub LegendsQuestGameObjectsSingleEvent1(LegendsQuestGameObjectsSingleEvent1Fields): SingleEvent, "com.openrsc.server.plugins.authentic.quests.members.legendsquest.obstacles.LegendsQuestGameObjects$1" [] {
        outer: LegendsQuestGameObjects,
        c_player: Player,
        c_object_x: i32,
        c_object_y: i32,
        c_obj: GameObject,
    }
    methods {
        SINGLE_EVENT_ACTION: fn(&Obj) = |this| LegendsQuestGameObjectsSingleEvent1::of(this).action();
    }
}

impl LegendsQuestGameObjectsSingleEvent1 {
    pub fn new(outer: &LegendsQuestGameObjects, c_player: &Player, c_object_x: i32, c_object_y: i32, c_obj: &GameObject, world: &World, owner: &Player, delay: i32, descriptor: &Str) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.f().c_player.set(c_player.clone());
        this.f().c_object_x.set(c_object_x);
        this.f().c_object_y.set(c_object_y);
        this.f().c_obj.set(c_obj.clone());
        this.init(world, owner, delay, descriptor);
        this
    }
    pub fn init(&self, world: &World, owner: &Player, delay: i32, descriptor: &Str) {
        SingleEvent::init(self, world, owner, delay, descriptor);
    }
    pub fn action(&self) {
        let what_object: GameObject = self.f().c_player.get().get_world().get_region_manager().get_region(&Point::location(self.f().c_object_x.get(), self.f().c_object_y.get())).get_game_object_2(&Point::location(self.f().c_object_x.get(), self.f().c_object_y.get()), &self.f().c_player.get());
        if !what_object.is_null() && what_object.get_id() == LegendsQuestGameObjects::CRAFTED_TOTEM_POLE {
            self.f().c_obj.get().get_world().register_game_object(&GameObject::new_5(&self.f().c_obj.get().get_world(), &self.f().c_obj.get().get_location(), LegendsQuestGameObjects::FERTILE_EARTH, self.f().c_obj.get().get_direction(), self.f().c_obj.get().get_type()));
        }
    }
}

class! {
    pub LegendsQuestGameObjectsSingleEvent2(LegendsQuestGameObjectsSingleEvent2Fields): SingleEvent, "com.openrsc.server.plugins.authentic.quests.members.legendsquest.obstacles.LegendsQuestGameObjects$2" [] {
        outer: LegendsQuestGameObjects,
        c_player: Player,
        c_object_x: i32,
        c_object_y: i32,
        c_obj: GameObject,
    }
    methods {
        SINGLE_EVENT_ACTION: fn(&Obj) = |this| LegendsQuestGameObjectsSingleEvent2::of(this).action();
    }
}

impl LegendsQuestGameObjectsSingleEvent2 {
    pub fn new(outer: &LegendsQuestGameObjects, c_player: &Player, c_object_x: i32, c_object_y: i32, c_obj: &GameObject, world: &World, owner: &Player, delay: i32, descriptor: &Str) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.f().c_player.set(c_player.clone());
        this.f().c_object_x.set(c_object_x);
        this.f().c_object_y.set(c_object_y);
        this.f().c_obj.set(c_obj.clone());
        this.init(world, owner, delay, descriptor);
        this
    }
    pub fn init(&self, world: &World, owner: &Player, delay: i32, descriptor: &Str) {
        SingleEvent::init(self, world, owner, delay, descriptor);
    }
    pub fn action(&self) {
        let what_object: GameObject = self.f().c_player.get().get_world().get_region_manager().get_region(&Point::location(self.f().c_object_x.get(), self.f().c_object_y.get())).get_game_object_2(&Point::location(self.f().c_object_x.get(), self.f().c_object_y.get()), &self.f().c_player.get());
        if !what_object.is_null() && what_object.get_id() == LegendsQuestGameObjects::TRIMMED_YOMMI_TREE {
            self.f().c_obj.get().get_world().register_game_object(&GameObject::new_5(&self.f().c_obj.get().get_world(), &self.f().c_obj.get().get_location(), LegendsQuestGameObjects::FERTILE_EARTH, self.f().c_obj.get().get_direction(), self.f().c_obj.get().get_type()));
        }
    }
}

class! {
    pub LegendsQuestGameObjectsSingleEvent3(LegendsQuestGameObjectsSingleEvent3Fields): SingleEvent, "com.openrsc.server.plugins.authentic.quests.members.legendsquest.obstacles.LegendsQuestGameObjects$3" [] {
        outer: LegendsQuestGameObjects,
        c_player: Player,
        c_object_x: i32,
        c_object_y: i32,
        c_obj: GameObject,
    }
    methods {
        SINGLE_EVENT_ACTION: fn(&Obj) = |this| LegendsQuestGameObjectsSingleEvent3::of(this).action();
    }
}

impl LegendsQuestGameObjectsSingleEvent3 {
    pub fn new(outer: &LegendsQuestGameObjects, c_player: &Player, c_object_x: i32, c_object_y: i32, c_obj: &GameObject, world: &World, owner: &Player, delay: i32, descriptor: &Str) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.f().c_player.set(c_player.clone());
        this.f().c_object_x.set(c_object_x);
        this.f().c_object_y.set(c_object_y);
        this.f().c_obj.set(c_obj.clone());
        this.init(world, owner, delay, descriptor);
        this
    }
    pub fn init(&self, world: &World, owner: &Player, delay: i32, descriptor: &Str) {
        SingleEvent::init(self, world, owner, delay, descriptor);
    }
    pub fn action(&self) {
        let what_object: GameObject = self.f().c_player.get().get_world().get_region_manager().get_region(&Point::location(self.f().c_object_x.get(), self.f().c_object_y.get())).get_game_object_2(&Point::location(self.f().c_object_x.get(), self.f().c_object_y.get()), &self.f().c_player.get());
        if !what_object.is_null() && what_object.get_id() == LegendsQuestGameObjects::CHOPPED_YOMMI_TREE {
            self.f().c_obj.get().get_world().register_game_object(&GameObject::new_5(&self.f().c_obj.get().get_world(), &self.f().c_obj.get().get_location(), LegendsQuestGameObjects::FERTILE_EARTH, self.f().c_obj.get().get_direction(), self.f().c_obj.get().get_type()));
        }
    }
}

class! {
    pub LegendsQuestGameObjectsSingleEvent4(LegendsQuestGameObjectsSingleEvent4Fields): SingleEvent, "com.openrsc.server.plugins.authentic.quests.members.legendsquest.obstacles.LegendsQuestGameObjects$4" [] {
        outer: LegendsQuestGameObjects,
        c_player: Player,
        c_object_x: i32,
        c_object_y: i32,
        c_obj: GameObject,
    }
    methods {
        SINGLE_EVENT_ACTION: fn(&Obj) = |this| LegendsQuestGameObjectsSingleEvent4::of(this).action();
    }
}

impl LegendsQuestGameObjectsSingleEvent4 {
    pub fn new(outer: &LegendsQuestGameObjects, c_player: &Player, c_object_x: i32, c_object_y: i32, c_obj: &GameObject, world: &World, owner: &Player, delay: i32, descriptor: &Str) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.f().c_player.set(c_player.clone());
        this.f().c_object_x.set(c_object_x);
        this.f().c_object_y.set(c_object_y);
        this.f().c_obj.set(c_obj.clone());
        this.init(world, owner, delay, descriptor);
        this
    }
    pub fn init(&self, world: &World, owner: &Player, delay: i32, descriptor: &Str) {
        SingleEvent::init(self, world, owner, delay, descriptor);
    }
    pub fn action(&self) {
        let what_object: GameObject = self.f().c_player.get().get_world().get_region_manager().get_region(&Point::location(self.f().c_object_x.get(), self.f().c_object_y.get())).get_game_object_2(&Point::location(self.f().c_object_x.get(), self.f().c_object_y.get()), &self.f().c_player.get());
        if !what_object.is_null() && what_object.get_id() == LegendsQuestGameObjects::GROWN_YOMMI_TREE {
            self.f().c_obj.get().get_world().register_game_object(&GameObject::new_5(&self.f().c_obj.get().get_world(), &self.f().c_obj.get().get_location(), LegendsQuestGameObjects::ROTTEN_YOMMI_TREE, self.f().c_obj.get().get_direction(), self.f().c_obj.get().get_type()));
            if self.f().c_player.get().is_logged_in() {
                self.f().c_player.get().message(&s("The Yommi tree is past it's prime and dies ."));
            }
            Functions::addloc_3(&self.f().c_obj.get().get_world(), &self.f().c_obj.get().get_loc(), 60000);
        }
    }
}

class! {
    pub LegendsQuestGameObjectsSingleEvent5(LegendsQuestGameObjectsSingleEvent5Fields): SingleEvent, "com.openrsc.server.plugins.authentic.quests.members.legendsquest.obstacles.LegendsQuestGameObjects$5" [] {
        outer: LegendsQuestGameObjects,
        c_player: Player,
        c_object_x: i32,
        c_object_y: i32,
        c_obj: GameObject,
    }
    methods {
        SINGLE_EVENT_ACTION: fn(&Obj) = |this| LegendsQuestGameObjectsSingleEvent5::of(this).action();
    }
}

impl LegendsQuestGameObjectsSingleEvent5 {
    pub fn new(outer: &LegendsQuestGameObjects, c_player: &Player, c_object_x: i32, c_object_y: i32, c_obj: &GameObject, world: &World, owner: &Player, delay: i32, descriptor: &Str) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.f().c_player.set(c_player.clone());
        this.f().c_object_x.set(c_object_x);
        this.f().c_object_y.set(c_object_y);
        this.f().c_obj.set(c_obj.clone());
        this.init(world, owner, delay, descriptor);
        this
    }
    pub fn init(&self, world: &World, owner: &Player, delay: i32, descriptor: &Str) {
        SingleEvent::init(self, world, owner, delay, descriptor);
    }
    pub fn action(&self) {
        let what_object: GameObject = self.f().c_player.get().get_world().get_region_manager().get_region(&Point::location(self.f().c_object_x.get(), self.f().c_object_y.get())).get_game_object_2(&Point::location(self.f().c_object_x.get(), self.f().c_object_y.get()), &self.f().c_player.get());
        if !what_object.is_null() && what_object.get_id() == LegendsQuestGameObjects::YOMMI_TREE {
            self.f().c_obj.get().get_world().register_game_object(&GameObject::new_world_point_int_int_int_string(&self.f().c_obj.get().get_world(), &self.f().c_obj.get().get_location(), LegendsQuestGameObjects::DEAD_YOMMI_TREE, self.f().c_obj.get().get_direction(), self.f().c_obj.get().get_type(), &self.f().c_player.get().get_username()));
            if self.f().c_player.get().is_logged_in() {
                self.f().c_player.get().message(&s("The Sapling dies."));
            }
            Functions::addloc_3(&self.f().c_obj.get().get_world(), &self.f().c_obj.get().get_loc(), 60000);
        }
    }
}
