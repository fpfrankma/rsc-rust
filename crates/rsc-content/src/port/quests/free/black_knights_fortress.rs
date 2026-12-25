// Translated from com.openrsc.server.plugins.authentic.quests.free.BlackKnightsFortress by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub BlackKnightsFortress(BlackKnightsFortressFields): Obj, "com.openrsc.server.plugins.authentic.quests.free.BlackKnightsFortress" [QuestInterface, TalkNpcTrigger, OpLocTrigger, UseLocTrigger, OpBoundTrigger] {
    }
    methods {
        QUEST_INTERFACE_GET_QUEST_ID: fn(&Obj) -> i32 = |this| BlackKnightsFortress::of(this).get_quest_id();
        QUEST_INTERFACE_GET_QUEST_NAME: fn(&Obj) -> Str = |this| BlackKnightsFortress::of(this).get_quest_name();
        QUEST_INTERFACE_GET_QUEST_POINTS: fn(&Obj) -> i32 = |this| BlackKnightsFortress::of(this).get_quest_points();
        QUEST_INTERFACE_IS_MEMBERS: fn(&Obj) -> bool = |this| BlackKnightsFortress::of(this).is_members();
        QUEST_INTERFACE_HANDLE_REWARD: for<'b> fn(&'b Obj, &'b Player) -> Later<'b, ()> = |this, player| BlackKnightsFortress::of(this).handle_reward(player);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| BlackKnightsFortress::of(this).on_talk_npc(player, n);
        USE_LOC_TRIGGER_ON_USE_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Item) -> Later<'b, ()> = |this, player, obj, item| BlackKnightsFortress::of(this).on_use_loc(player, obj, item);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| BlackKnightsFortress::of(this).block_talk_npc(player, n);
        USE_LOC_TRIGGER_BLOCK_USE_LOC: fn(&Obj, &Player, &GameObject, &Item) -> bool = |this, player, obj, item| BlackKnightsFortress::of(this).block_use_loc(player, obj, item);
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| BlackKnightsFortress::of(this).block_op_loc(player, obj, command);
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, command| BlackKnightsFortress::of(this).on_op_loc(player, obj, command);
        OP_BOUND_TRIGGER_BLOCK_OP_BOUND: fn(&Obj, &Player, &GameObject, Option<i32>) -> bool = |this, player, obj, click| BlackKnightsFortress::of(this).block_op_bound(player, obj, click);
        OP_BOUND_TRIGGER_ON_OP_BOUND: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, Option<i32>) -> Later<'b, ()> = |this, player, obj, click| BlackKnightsFortress::of(this).on_op_bound(player, obj, click);
    }
}

impl BlackKnightsFortress {
    pub const LISTEN_GRILL: i32 = 148;
    pub const DOOR_ENTRANCE: i32 = 38;
    pub const HOLE: i32 = 154;
    #[allow(non_snake_case)]
    pub fn DOOR_LOCATION() -> &'static Field<Point> {
        static_field!(Point = Point::location(271, 441))
    }
    #[allow(non_snake_case)]
    pub fn DOOR2_LOCATION() -> &'static Field<Point> {
        static_field!(Point = Point::location(275, 439))
    }
    #[allow(non_snake_case)]
    pub fn DOOR3_LOCATION() -> &'static Field<Point> {
        static_field!(Point = Point::location(278, 443))
    }
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn get_quest_id(&self) -> i32 {
        return ServerConstantsQuests::BLACK_KNIGHTS_FORTRESS;
    }
    pub fn get_quest_name(&self) -> Str {
        return s("Black knight's fortress");
    }
    pub fn get_quest_points(&self) -> i32 {
        return Quest::BLACK_KNIGHTS_FORTRESS().get().reward().get_quest_points();
    }
    pub fn is_members(&self) -> bool {
        return false;
    }
    pub fn handle_reward<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            player.message(&s("Sir Amik hands you 2500 coins"));
            Functions::give(player, ItemId::COINS.id(), 2500);
            player.message(&s("Well done.You have completed the Black Knights fortress quest"));
            let reward: QuestReward = Quest::BLACK_KNIGHTS_FORTRESS().get().reward();
            for xp_reward in reward.get_xp_rewards().each() {
                Functions::inc_stat(player, xp_reward.get_skill().id(), Some(xp_reward.get_base_xp()), Some(xp_reward.get_var_xp()));
            }
            Functions::inc_qp(player, Some(reward.get_quest_points()), true);
        })
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::SIR_AMIK_VARZE.id() {
                self.handle_sir_amik_varze(player, n).await;
            }
        })
    }
    pub fn handle_sir_amik_varze<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            match player.get_quest_stage_questinterface(&self.up()) {
                0 => {
                    Functions::npcsay(player, n, &arr!([s("I am the leader of the white knights of Falador"), s("Why do you seek my audience?")])).await;
                    let menu: i32 = Functions::multi_3(player, n, &arr!([s("I seek a quest"), s("I don't I'm just looking around")])).await;
                    if menu == 0 {
                        if player.get_quest_points() < 12 {
                            Functions::npcsay(player, n, &arr!([s("Well I do have a task, but it is very dangerous"), s("and it's critical to us that no mistakes are made"), s("I couldn't possibly let an unexperienced quester like yourself go")])).await;
                            player.message(&s("You need 12 quest points to start this quest"));
                            return;
                        }
                        Functions::npcsay(player, n, &arr!([s("Well I need some spy work doing"), s("It's quite dangerous"), s("You will need to go into the Black Knight's fortress")])).await;
                        let sub_menu: i32 = Functions::multi_3(player, n, &arr!([s("I laugh in the face of danger"), s("I go and cower in a corner at the first sign of danger")])).await;
                        if sub_menu == 0 {
                            Functions::npcsay(player, n, &arr!([s("Well that's good"), s("Don't get too overconfident though"), s("You've come along just right actually"), s("All of my knights are known to the black knights already"), s("Subtlety isn't exactly our strong point")])).await;
                            Functions::say_3(player, n, &arr!([s("So what needs doing?")])).await;
                            Functions::npcsay(player, n, &arr!([s("Well the black knights have started making strange threats to us"), s("Demanding large amounts of money and land"), s("And threataning to invade Falador if we don't pay"), s("Now normally this wouldn't be a problem"), s("But they claim to have a powerful new secret weapon"), s("What I want you to do is get inside their fortress"), s("Find out what their secret weapon is"), s("And then sabotage it"), s("You will be well paid")])).await;
                            Functions::say_3(player, n, &arr!([s("OK I'll give it a try")])).await;
                            player.update_quest_stage(self.get_quest_id(), 1);
                        } else if sub_menu == 1 {
                            Functions::npcsay(player, n, &arr!([s("Err"), s("Well"), s("spy work does involve a little hiding in corners I suppose")])).await;
                            let sub: i32 = Functions::multi_3(player, n, &arr!([s("Oh I suppose I'll give it a go then"), s("No I'm not convinced")])).await;
                            if sub == 0 {
                                Functions::say_3(player, n, &arr!([s("So what needs doing?")])).await;
                                Functions::npcsay(player, n, &arr!([s("Well the black knights have started making strange threats to us"), s("Demanding large amounts of money and land"), s("And threataning to invade Falador if we don't pay"), s("Now normally this wouldn't be a problem"), s("But they claim to have a powerful new secret weapon"), s("What I want you to do is get inside their fortress"), s("Find out what their secret weapon is"), s("And then sabotage it"), s("You will be well paid")])).await;
                                Functions::say_3(player, n, &arr!([s("OK I'll give it a try")])).await;
                                player.update_quest_stage(self.get_quest_id(), 1);
                            }
                        }
                    } else if menu == 1 {
                        Functions::npcsay(player, n, &arr!([s("Ok, don't break anything")])).await;
                    }
                }
                1 => {
                    Functions::npcsay(player, n, &arr!([s("How's the mission going?")])).await;
                    Functions::say_3(player, n, &arr!([s("I haven't managed to find what the secret weapon is yet.")])).await;
                }
                2 => {
                    Functions::npcsay(player, n, &arr!([s("How's the mission going?")])).await;
                    Functions::say_3(player, n, &arr!([s("I've found out what the black knight's secret weapon is."), s("It's a potion of invincibility.")])).await;
                    Functions::npcsay(player, n, &arr!([s("That is bad news."), s("If you can sabotage it somehow, you will be paid well.")])).await;
                }
                3 => {
                    Functions::say_3(player, n, &arr!([s("I have ruined the black knight's invincibilty potion."), s("That should put a stop to your problem.")])).await;
                    Functions::npcsay(player, n, &arr!([s("Yes we have just received a message from the black knights."), s("Saying they withdraw their demands."), s("Which confirms your story")])).await;
                    Functions::say_3(player, n, &arr!([s("You said you were going to pay me")])).await;
                    Functions::npcsay(player, n, &arr!([s("Yes that's right")])).await;
                    player.send_quest_complete(ServerConstantsQuests::BLACK_KNIGHTS_FORTRESS).await;
                }
                -1 => {
                    Functions::say_3(player, n, &arr!([s("Hello Sir Amik")])).await;
                    Functions::npcsay(player, n, &arr!([s("Hello friend")])).await;
                }
                _ => {}
            }
        })
    }
    pub fn on_use_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            match obj.get_id() {
                BlackKnightsFortress::HOLE => {
                    if item.get_catalog_id() == ItemId::CABBAGE.id() && player.get_quest_stage_questinterface(&self.up()) == 2 {
                        if player.get_carried_items().remove(&Item::new(ItemId::CABBAGE.id())) != -1 {
                            Functions::mes(&arr!([s("You drop a cabbage down the hole.")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("The cabbage lands in the cauldron below.")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("The mixture in the cauldron starts to froth and bubble.")]));
                            Functions::delay_1(3).await;
                            Functions::mes(&arr!([s("You hear the witch groan in dismay.")]));
                            Functions::delay_1(3).await;
                            Functions::say_3(player, &null(), &arr!([s("Right I think that's successfully sabotaged the secret weapon.")])).await;
                            player.update_quest_stage_questinterface_int(&self.up(), 3);
                        }
                    } else if item.get_catalog_id() == ItemId::SPECIAL_DEFENSE_CABBAGE.id() && player.get_quest_stage_questinterface(&self.up()) == 2 {
                        Functions::mes(&arr!([s("This is the wrong sort of cabbage!")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("You are meant to be hindering the witch.")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("Not helping her.")]));
                        Functions::delay_1(3).await;
                    } else {
                        Functions::say_3(player, &null(), &arr!([s("Why would I want to do that?")])).await;
                    }
                }
                _ => {}
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::SIR_AMIK_VARZE.id();
    }
    pub fn block_use_loc(&self, player: &Player, obj: &GameObject, item: &Item) -> bool {
        return obj.get_id() == BlackKnightsFortress::HOLE;
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        return obj.get_id() == BlackKnightsFortress::LISTEN_GRILL;
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            match obj.get_id() {
                BlackKnightsFortress::LISTEN_GRILL => {
                    if player.get_quest_stage_questinterface(&self.up()) == 1 {
                        let black_knight: Npc = Functions::ifnearvisnpc(player, NpcId::BLACK_KNIGHT_FORTRESS.id(), 20);
                        let witch: Npc = Functions::ifnearvisnpc(player, NpcId::WITCH_FORTRESS.id(), 20);
                        let greldo: Npc = Functions::ifnearvisnpc(player, NpcId::GRELDO.id(), 20);
                        if witch.is_null() || black_knight.is_null() || greldo.is_null() {
                            return;
                        }
                        Functions::npcsay(player, &black_knight, &arr!([s("So how's the secret weapon coming along?")])).await;
                        Functions::npcsay(player, &witch, &arr!([s("The invincibility potion is almost ready"), s("It's taken me five years but it's almost ready"), s("Greldo the Goblin here"), s("Is just going to fetch the last ingredient for me"), s("It's a specially grown cabbage"), s("Grown by my cousin Helda who lives in Draynor Manor"), s("The soil there is slightly magical"), s("And it gives the cabbages slight magic properties"), s("Not to mention the trees"), s("Now remember Greldo only a Draynor Manor cabbage will do"), s("Don't get lazy and bring any old cabbage"), s("That would entirely wreck the potion")])).await;
                        Functions::npcsay(player, &greldo, &arr!([s("Yeth Mithreth")])).await;
                        player.update_quest_stage_questinterface_int(&self.up(), 2);
                    } else {
                        player.message(&s("I can't hear much right now"));
                    }
                }
                _ => {}
            }
        })
    }
    pub fn block_op_bound(&self, player: &Player, obj: &GameObject, click: Option<i32>) -> bool {
        if obj.get_id() == 38 && obj.get_location().obj().equals(&BlackKnightsFortress::DOOR_LOCATION().get().obj()) {
            return true;
        }
        if obj.get_id() == 39 && obj.get_location().obj().equals(&BlackKnightsFortress::DOOR2_LOCATION().get().obj()) {
            return true;
        }
        if obj.get_id() == 40 && obj.get_location().obj().equals(&BlackKnightsFortress::DOOR3_LOCATION().get().obj()) {
            return true;
        }
        return false;
    }
    pub fn on_op_bound<'a>(&'a self, player: &'a Player, obj: &'a GameObject, click: Option<i32>) -> Later<'a, ()> {
        Box::pin(async move {
            match obj.get_id() {
                BlackKnightsFortress::DOOR_ENTRANCE => {
                    if obj.get_location().obj().equals(&BlackKnightsFortress::DOOR_LOCATION().get().obj()) && player.get_x() <= 270 {
                        if (player.get_carried_items().get_equipment().has_equipped(ItemId::IRON_CHAIN_MAIL_BODY.id()) || player.get_carried_items().get_equipment().has_equipped(ItemId::IRON_CHAIN_MAIL_TOP.id())) && player.get_carried_items().get_equipment().has_equipped(ItemId::MEDIUM_BRONZE_HELMET.id()) {
                            Functions::do_door(obj, player);
                            player.teleport_3(271, 441, false);
                        } else {
                            let guard: Npc = Functions::ifnearvisnpc(player, NpcId::GUARD_FORTRESS.id(), 20);
                            if !guard.is_null() {
                                Functions::npcsay(player, &guard, &arr!([s("Heh you can't come in here"), s("This is a high security military installation")])).await;
                                let option: i32 = Functions::multi_3(player, &guard, &arr!([s("Yes but I work here"), s("Oh sorry"), s("So who does it belong to?")])).await;
                                if option == 0 {
                                    Functions::npcsay(player, &guard, &arr!([s("Well this is the guards entrance"), s("And I might be new here"), s("But I can tell you're not a guard"), s("You're not even wearing proper guards uniform")])).await;
                                    let sub_menu: i32 = Functions::multi_3(player, &guard, &arr!([s("Pleaasse let me in"), s("So what is this uniform?")])).await;
                                    if sub_menu == 0 {
                                        Functions::npcsay(player, &guard, &arr!([s("Go away, you're getting annoying")])).await;
                                    } else if sub_menu == 1 {
                                        Functions::npcsay(player, &guard, &arr!([s("Well you can see me wearing it"), s("It's iron chain mail and a medium bronze helmet")])).await;
                                    }
                                } else if option == 1 {
                                    Functions::npcsay(player, &guard, &arr!([s("Don't let it happen again")])).await;
                                } else if option == 2 {
                                    Functions::npcsay(player, &guard, &arr!([s("This fortress belongs to the order of black knights known as the Kinshra")])).await;
                                }
                            }
                        }
                    } else {
                        Functions::do_door(obj, player);
                    }
                }
                39 => {
                    if obj.get_location().obj().equals(&BlackKnightsFortress::DOOR2_LOCATION().get().obj()) && player.get_x() <= 274 {
                        let guard: Npc = Functions::ifnearvisnpc(player, NpcId::GUARD_FORTRESS.id(), 20);
                        if !guard.is_null() {
                            Functions::npcsay(player, &guard, &arr!([s("I wouldn't go in there if I woz you"), s("Those black knights are in an important meeting"), s("They said they'd kill anyone who went in there")])).await;
                            let option: i32 = Functions::multi_3(player, &guard, &arr!([s("Ok I won't"), s("I don't care I'm going in anyway")])).await;
                            if option == 1 {
                                Functions::do_door(obj, player);
                                let n: Npc = Functions::ifnearvisnpc(player, NpcId::BLACK_KNIGHT.id(), 7);
                                if !n.is_null() && !n.is_chasing() {
                                    n.set_chasing(player);
                                    AggroEvent::new(&n.get_world(), &n, player);
                                }
                            }
                        }
                    } else if obj.get_location().obj().equals(&BlackKnightsFortress::DOOR2_LOCATION().get().obj()) && player.get_x() <= 275 {
                        Functions::do_door(obj, player);
                    }
                }
                40 => {
                    if obj.get_location().obj().equals(&BlackKnightsFortress::DOOR3_LOCATION().get().obj()) && player.get_y() <= 442 {
                        let npc: Npc = Functions::ifnearvisnpc(player, 5, NpcId::BLACK_KNIGHT.id());
                        let count_not_able_chase: i32 = 0;
                        if npc.is_null() {
                            Functions::do_door(obj, player);
                        } else {
                            if !npc.is_chasing() {
                                npc.set_chasing(player);
                                AggroEvent::new(&npc.get_world(), &npc, player);
                            } else {
                                Functions::do_door(obj, player);
                            }
                        }
                    } else if obj.get_location().obj().equals(&BlackKnightsFortress::DOOR3_LOCATION().get().obj()) && player.get_y() <= 443 {
                        Functions::do_door(obj, player);
                    }
                }
                _ => {}
            }
        })
    }
}
