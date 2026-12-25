// Translated from com.openrsc.server.plugins.authentic.quests.members.TheHolyGrail by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub TheHolyGrail(TheHolyGrailFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.TheHolyGrail" [QuestInterface, TalkNpcTrigger, OpBoundTrigger, OpInvTrigger, KillNpcTrigger, TakeObjTrigger, OpLocTrigger] {
    }
    methods {
        QUEST_INTERFACE_GET_QUEST_ID: fn(&Obj) -> i32 = |this| TheHolyGrail::of(this).get_quest_id();
        QUEST_INTERFACE_GET_QUEST_NAME: fn(&Obj) -> Str = |this| TheHolyGrail::of(this).get_quest_name();
        QUEST_INTERFACE_GET_QUEST_POINTS: fn(&Obj) -> i32 = |this| TheHolyGrail::of(this).get_quest_points();
        QUEST_INTERFACE_IS_MEMBERS: fn(&Obj) -> bool = |this| TheHolyGrail::of(this).is_members();
        QUEST_INTERFACE_HANDLE_REWARD: for<'b> fn(&'b Obj, &'b Player) -> Later<'b, ()> = |this, player| TheHolyGrail::of(this).handle_reward(player);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| TheHolyGrail::of(this).block_talk_npc(player, n);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| TheHolyGrail::of(this).on_talk_npc(player, n);
        OP_BOUND_TRIGGER_BLOCK_OP_BOUND: fn(&Obj, &Player, &GameObject, Option<i32>) -> bool = |this, player, obj, click| TheHolyGrail::of(this).block_op_bound(player, obj, click);
        OP_BOUND_TRIGGER_ON_OP_BOUND: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, Option<i32>) -> Later<'b, ()> = |this, player, obj, click| TheHolyGrail::of(this).on_op_bound(player, obj, click);
        OP_INV_TRIGGER_BLOCK_OP_INV: fn(&Obj, &Player, Option<i32>, &Item, &Str) -> bool = |this, player, inv_index, item, command| TheHolyGrail::of(this).block_op_inv(player, inv_index, item, command);
        OP_INV_TRIGGER_ON_OP_INV: for<'b> fn(&'b Obj, &'b Player, Option<i32>, &'b Item, &'b Str) -> Later<'b, ()> = |this, player, inv_index, item, command| TheHolyGrail::of(this).on_op_inv(player, inv_index, item, command);
        KILL_NPC_TRIGGER_BLOCK_KILL_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| TheHolyGrail::of(this).block_kill_npc(player, n);
        KILL_NPC_TRIGGER_ON_KILL_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, npc| TheHolyGrail::of(this).on_kill_npc(player, npc);
        TAKE_OBJ_TRIGGER_ON_TAKE_OBJ: for<'b> fn(&'b Obj, &'b Player, &'b GroundItem) -> Later<'b, ()> = |this, player, i| TheHolyGrail::of(this).on_take_obj(player, i);
        TAKE_OBJ_TRIGGER_BLOCK_TAKE_OBJ: fn(&Obj, &Player, &GroundItem) -> bool = |this, player, i| TheHolyGrail::of(this).block_take_obj(player, i);
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| TheHolyGrail::of(this).block_op_loc(player, obj, command);
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, command| TheHolyGrail::of(this).on_op_loc(player, obj, command);
    }
}

impl TheHolyGrail {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn get_quest_id(&self) -> i32 {
        return ServerConstantsQuests::THE_HOLY_GRAIL;
    }
    pub fn get_quest_name(&self) -> Str {
        return s("The Holy Grail (members)");
    }
    pub fn get_quest_points(&self) -> i32 {
        return Quest::THE_HOLY_GRAIL().get().reward().get_quest_points();
    }
    pub fn is_members(&self) -> bool {
        return true;
    }
    pub fn handle_reward<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            player.message(&s("Well done you have completed the holy grail quest"));
            let reward: QuestReward = Quest::THE_HOLY_GRAIL().get().reward();
            Functions::inc_qp(player, Some(reward.get_quest_points()), true);
            for xp_reward in reward.get_xp_rewards().each() {
                Functions::inc_stat(player, xp_reward.get_skill().id(), Some(xp_reward.get_base_xp()), Some(xp_reward.get_var_xp()));
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return DataConversions::in_array(&arr!([NpcId::MERLIN_LIBRARY.id(), NpcId::BLACK_KNIGHT_TITAN.id(), NpcId::UNHAPPY_PEASANT.id(), NpcId::FISHERMAN.id(), NpcId::FISHER_KING.id(), NpcId::KING_PERCIVAL.id(), NpcId::HAPPY_PEASANT.id()]), n.get_id());
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::MERLIN_LIBRARY.id() {
                match player.get_quest_stage(ServerConstantsQuests::THE_HOLY_GRAIL) {
                    1 | 2 | 3 => {
                        Functions::say_3(player, n, &arr!([s("Hello King Arthur has sent me on a quest for the holy grail"), s("He thought you could offer some assistance")])).await;
                        Functions::npcsay(player, n, &arr!([s("Ah yes the holy grail"), s("That is a powerful artifact indeed"), s("Returning it here would help Camelot a lot"), s("Due to its nature the holy grail is likely to reside in a holy place")])).await;
                        Functions::say_3(player, n, &arr!([s("Any suggestions?")])).await;
                        Functions::npcsay(player, n, &arr!([s("I believe there is a holy island somewhere not far away"), s("I'm not entirely sure"), s("I spent too long inside that crystal"), s("Anyway go and talk to someone over there"), s("I suppose you could also try speaking to Sir Galahad"), s("He returned from the quest many years after everyone else"), s("He seems to know something about it"), s("but he can only speak about those experiences cryptically")])).await;
                        if player.get_quest_stage_questinterface(&self.up()) == 1 {
                            Functions::set_quest_stage(player, &self.up(), 2);
                        }
                        let menu: i32 = Functions::multi_4(player, n, false, &arr!([s("Thankyou for the advice"), s("Where can I find Sir Galahad?")])).await;
                        if menu == 0 {
                            Functions::say_3(player, n, &arr!([s("Thankyou for the advice")])).await;
                        } else if menu == 1 {
                            Functions::say_3(player, n, &arr!([s("Where can I find Sir Galahad")])).await;
                            Functions::npcsay(player, n, &arr!([s("Galahad now lives a life of religious contemplation"), s("He lives somewhere west of McGrubors Wood")])).await;
                        }
                    }
                    -1 => {
                        Functions::npcsay(player, n, &arr!([s("hello I'm working on a new spell"), s("To turn people into hedgehogs")])).await;
                    }
                    _ => {}
                }
            } else if n.get_id() == NpcId::BLACK_KNIGHT_TITAN.id() {
                Functions::npcsay(player, n, &arr!([s("I am the black knight titan"), s("You must pass through me before you can continue in this realm")])).await;
                let menu: i32 = Functions::multi_3(player, n, &arr!([s("Ok, have at ye oh evil knight"), s("Actually I think I'll run away")])).await;
                if menu == 0 {
                    Functions::delay_1(2).await;
                    n.set_chasing(player);
                }
            } else if n.get_id() == NpcId::UNHAPPY_PEASANT.id() {
                Functions::npcsay(player, n, &arr!([s("Woe is me"), s("Our crops are all failing"), s("How shall I feed myself this winter?")])).await;
            } else if n.get_id() == NpcId::FISHERMAN.id() {
                Functions::npcsay(player, n, &arr!([s("Hi - I don't get many visitors here")])).await;
                let menu: i32 = Functions::multi_3(player, n, &arr!([s("How's the fishing?"), s("Any idea how to get into the castle?"), s("Yes well this place is a dump")])).await;
                if menu == 0 {
                    Functions::npcsay(player, n, &arr!([s("Not amazing"), s("Not many fish can live in this gungey stuff"), s("I remember when this was a pleasant river"), s("Teaming with every sort of fish")])).await;
                } else if menu == 1 {
                    Functions::npcsay(player, n, &arr!([s("why thats easy"), s("just ring one of the bells outside")])).await;
                    Functions::say_3(player, n, &arr!([s("I didn't see any bells")])).await;
                    Functions::npcsay(player, n, &arr!([s("You must be blind then"), s("There's always bells there when I go to the castle")])).await;
                    Functions::addobject(ItemId::BELL.id(), 1, 421, 30, player);
                } else if menu == 2 {
                    Functions::npcsay(player, n, &arr!([s("This place used to be very beautiful"), s("However as our king grows old and weak"), s("the land seems to be dying too")])).await;
                }
            } else if n.get_id() == NpcId::FISHER_KING.id() {
                Functions::npcsay(player, n, &arr!([s("Ah you got inside at last"), s("You spent all that time fumbling around outside"), s("I thought you'd never make it here")])).await;
                if player.get_quest_stage_questinterface(&self.up()) == 3 {
                    player.update_quest_stage_questinterface_int(&self.up(), 4);
                }
                let menu: i32 = Functions::multi_3(player, n, &arr!([s("How did you know what I have been doing?"), s("I seek the holy grail"), s("You don't look too well")])).await;
                if menu == 0 {
                    Functions::npcsay(player, n, &arr!([s("Oh I can see what is happening in my realm"), s("I have sent clues to help you get here"), s("Such as the fisherman"), s("And the crone")])).await;
                    let mm: i32 = Functions::multi_3(player, n, &arr!([s("I seek the holy grail"), s("You don't look too well"), s("Do you mind if I have a look around?")])).await;
                    if mm == 0 {
                        Functions::npcsay(player, n, &arr!([s("Ah excellent, a knight come to seek the holy grail"), s("Maybe now our land can be restored to it's former glory"), s("At the moment the grail cannot be removed from the castle"), s("legend has it a questing knight will one day"), s("Work out how to restore our land"), s("then he will claim the grail as his prize")])).await;
                        Functions::say_3(player, n, &arr!([s("Any ideas how I can restore the land?")])).await;
                        Functions::npcsay(player, n, &arr!([s("None at all")])).await;
                        let m: i32 = Functions::multi_4(player, n, false, &arr!([s("You don't look to well"), s("Do you mind if I have a look around?")])).await;
                        if m == 0 {
                            Functions::say_3(player, n, &arr!([s("You don't look too well")])).await;
                            Functions::npcsay(player, n, &arr!([s("Nope I don't feel so good either"), s("I fear my life is running short"), s("Alas my son and heir is not here"), s("I am waiting for my son to return to this castle"), s("If you could find my son that would be a great weight off my shoulders")])).await;
                            Functions::say_3(player, n, &arr!([s("Who is your son?")])).await;
                            Functions::npcsay(player, n, &arr!([s("He is known as Percival"), s("I believe he is a knight of the round table")])).await;
                            Functions::say_3(player, n, &arr!([s("I shall go and see if I can find him")])).await;
                        } else if m == 1 {
                            Functions::say_3(player, n, &arr!([s("Do you mind if I have a look around?")])).await;
                            Functions::npcsay(player, n, &arr!([s("No not at all, be my guest")])).await;
                        }
                    } else if mm == 1 {
                        Functions::npcsay(player, n, &arr!([s("Nope I don't feel so good either"), s("I fear my life is running short"), s("Alas my son and heir is not here"), s("I am waiting for my son to return to this castle"), s("If you could find my son that would be a great weight off my shoulders")])).await;
                        Functions::say_3(player, n, &arr!([s("Who is your son?")])).await;
                        Functions::npcsay(player, n, &arr!([s("He is known as Percival"), s("I believe he is a knight of the round table")])).await;
                        Functions::say_3(player, n, &arr!([s("I shall go and see if I can find him")])).await;
                    } else if mm == 2 {
                        Functions::npcsay(player, n, &arr!([s("No not at all, be my guest")])).await;
                    }
                } else if menu == 1 {
                    Functions::npcsay(player, n, &arr!([s("Ah excellent, a knight come to seek the holy grail"), s("Maybe now our land can be restored to it's former glory"), s("At the moment the grail cannot be removed from the castle"), s("legend has it a questing knight will one day"), s("Work out how to restore our land"), s("then he will claim the grail as his prize")])).await;
                    Functions::say_3(player, n, &arr!([s("Any ideas how I can restore the land?")])).await;
                    Functions::npcsay(player, n, &arr!([s("None at all")])).await;
                    let m: i32 = Functions::multi_4(player, n, false, &arr!([s("You don't look to well"), s("Do you mind if I have a look around?")])).await;
                    if m == 0 {
                        Functions::say_3(player, n, &arr!([s("You don't look too well")])).await;
                        Functions::npcsay(player, n, &arr!([s("Nope I don't feel so good either"), s("I fear my life is running short"), s("Alas my son and heir is not here"), s("I am waiting for my son to return to this castle"), s("If you could find my son that would be a great weight off my shoulders")])).await;
                        Functions::say_3(player, n, &arr!([s("Who is your son?")])).await;
                        Functions::npcsay(player, n, &arr!([s("He is known as Percival"), s("I believe he is a knight of the round table")])).await;
                        Functions::say_3(player, n, &arr!([s("I shall go and see if I can find him")])).await;
                    } else if m == 1 {
                        Functions::say_3(player, n, &arr!([s("Do you mind if I have a look around?")])).await;
                        Functions::npcsay(player, n, &arr!([s("No not at all, be my guest")])).await;
                    }
                } else if menu == 2 {
                    Functions::npcsay(player, n, &arr!([s("Nope I don't feel so good either"), s("I fear my life is running short"), s("Alas my son and heir is not here"), s("I am waiting for my son to return to this castle"), s("If you could find my son that would be a great weight off my shoulders")])).await;
                    Functions::say_3(player, n, &arr!([s("Who is your son?")])).await;
                    Functions::npcsay(player, n, &arr!([s("He is known as Percival"), s("I believe he is a knight of the round table")])).await;
                    Functions::say_3(player, n, &arr!([s("I shall go and see if I can find him")])).await;
                }
            } else if n.get_id() == NpcId::KING_PERCIVAL.id() {
                Functions::npcsay(player, n, &arr!([s("You missed all the excitement"), s("I got here and agreed to take over duties as king here"), s("Then before my eyes the most miraculous changes occured here"), s("Grass and trees were growing outside before our very eyes"), s("Thankyou very much for showing me the way home")])).await;
            } else if n.get_id() == NpcId::HAPPY_PEASANT.id() {
                Functions::npcsay(player, n, &arr!([s("Oh happy day"), s("suddenly our crops are growing again"), s("It'll be a bumper harvest this year")])).await;
            }
        })
    }
    pub fn block_op_bound(&self, player: &Player, obj: &GameObject, click: Option<i32>) -> bool {
        return obj.get_id() == 117 || obj.get_id() == 116;
    }
    pub fn on_op_bound<'a>(&'a self, player: &'a Player, obj: &'a GameObject, click: Option<i32>) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == 117 {
                if player.get_quest_stage_questinterface(&self.up()) >= 1 && Functions::at_quest_stage(player, ServerConstantsQuests::MERLINS_CRYSTAL, -1) || player.get_quest_stage_questinterface(&self.up()) == -1 {
                    Functions::do_door(obj, player);
                } else {
                    player.message(&s("The door won't open"));
                }
            }
            if obj.get_id() == 116 {
                player.message(&s("You go through the door"));
                Functions::do_door(obj, player);
                if player.get_carried_items().get_inventory().count_id(ItemId::MAGIC_WHISTLE.id()) != 2 && (player.get_quest_stage(ServerConstantsQuests::THE_HOLY_GRAIL) >= 3 || player.get_quest_stage(ServerConstantsQuests::THE_HOLY_GRAIL) == -1) {
                    Functions::addobject(ItemId::MAGIC_WHISTLE.id(), 1, 204, 2440, player);
                    Functions::addobject(ItemId::MAGIC_WHISTLE.id(), 1, 204, 2440, player);
                }
            }
        })
    }
    pub fn block_op_inv(&self, player: &Player, inv_index: Option<i32>, item: &Item, command: &Str) -> bool {
        return item.get_catalog_id() == ItemId::MAGIC_WHISTLE.id() || item.get_catalog_id() == ItemId::BELL.id() || item.get_catalog_id() == ItemId::MAGIC_GOLDEN_FEATHER.id();
    }
    pub fn on_op_inv<'a>(&'a self, player: &'a Player, inv_index: Option<i32>, item: &'a Item, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if item.get_catalog_id() == ItemId::MAGIC_WHISTLE.id() {
                if player.get_location().in_bounds(490, 652, 491, 653) {
                    if player.get_quest_stage_questinterface(&self.up()) == 5 || player.get_quest_stage_questinterface(&self.up()) == -1 {
                        player.teleport_3(492, 18, false);
                    } else {
                        player.teleport_3(396, 18, false);
                    }
                } else if player.get_location().in_bounds(388, 4, 427, 40) {
                    player.teleport_3(490, 651, false);
                } else if player.get_location().in_bounds(484, 4, 523, 40) || player.get_location().in_bounds(511, 976, 519, 984) || player.get_location().in_bounds(511, 1920, 518, 1925) {
                    player.teleport_3(490, 651, false);
                } else {
                    Functions::mes(&arr!([s("The whistle makes no noise")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("It will not work in this location")]));
                    Functions::delay_1(3).await;
                }
            } else if item.get_catalog_id() == ItemId::BELL.id() {
                player.message(&s("Ting a ling a ling"));
                if player.get_location().in_bounds(411, 27, 425, 40) {
                    if DataConversions::get_random().next_boolean() {
                        let maiden: Npc = Functions::ifnearvisnpc(player, NpcId::MAIDEN.id(), 5);
                        if !maiden.is_null() {
                            Functions::npcsay(player, &maiden, &arr!([s("welcome to the grail castle"), s("you should come inside"), s("It's cold out there")])).await;
                        }
                    }
                    player.message(&s("Somehow you are now inside the castle"));
                    player.teleport_3(420, 35, false);
                }
            } else if item.get_catalog_id() == ItemId::MAGIC_GOLDEN_FEATHER.id() {
                let x: i32 = player.get_location().get_x();
                let y: i32 = player.get_location().get_y();
                let s_x: i32 = 328;
                let s_y: i32 = 446;
                let p_x: i32 = x - s_x;
                let p_y: i32 = y - s_y;
                if player.get_quest_stage_questinterface(&self.up()) == -1 {
                    player.message(&s("nothing interesting happens"));
                } else if i32::abs(p_y) > i32::abs(p_x) && y <= s_y {
                    player.message(&s("the feather points south"));
                } else if i32::abs(p_x) > i32::abs(p_y) && x > s_x {
                    player.message(&s("the feather points east"));
                } else if x < s_x {
                    player.message(&s("the feather points west"));
                } else if i32::abs(p_y) > i32::abs(p_x) && y >= s_y {
                    player.message(&s("the feather points north"));
                } else {
                }
            }
        })
    }
    pub fn block_kill_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::BLACK_KNIGHT_TITAN.id();
    }
    pub fn on_kill_npc<'a>(&'a self, player: &'a Player, npc: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if npc.get_id() == NpcId::BLACK_KNIGHT_TITAN.id() {
                if player.get_carried_items().get_equipment().has_equipped(ItemId::EXCALIBUR.id()) {
                    player.get_world().register_item(&GroundItem::new_6(&player.get_world(), ItemId::BIG_BONES.id(), npc.get_x(), npc.get_y(), 1, player));
                    npc.remove();
                    player.message(&s("Well done you have defeated the black knight titan"));
                    player.teleport_3(414, 11, false);
                } else {
                    let other_titan: Npc = Functions::ifnearvisnpc(player, NpcId::BLACK_KNIGHT_TITAN.id(), 5);
                    if other_titan.is_null() {
                        let new_titan: Npc = Functions::addnpc(&player.get_world(), NpcId::BLACK_KNIGHT_TITAN.id(), 413, 11);
                        npc.remove();
                    } else {
                        npc.teleport(413, 11);
                        npc.get_skills().set_level(Skill::HITS().get().id().unwrap(), npc.get_def().f().hits.get());
                        Functions::npcsay(player, &other_titan, &arr!([s("You can't defeat me little man"), s("I'm invincible!")])).await;
                        Mob::f(npc).killed.set(false);
                    }
                    player.message(&s("Maybe you need something more to beat the titan"));
                }
            }
        })
    }
    pub fn on_take_obj<'a>(&'a self, player: &'a Player, i: &'a GroundItem) -> Later<'a, ()> {
        Box::pin(async move {
            if i.get_id() == ItemId::HOLY_GRAIL.id() && i.get_x() == 418 && i.get_y() == 1924 {
                Functions::mes(&arr!([s("You feel that the grail shouldn't be moved")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("You must complete some task here before you are worthy")]));
                Functions::delay_1(3).await;
            }
        })
    }
    pub fn block_take_obj(&self, player: &Player, i: &GroundItem) -> bool {
        return i.get_id() == ItemId::HOLY_GRAIL.id() && i.get_x() == 418 && i.get_y() == 1924;
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        return obj.get_id() == 408;
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == 408 {
                if player.get_quest_stage_questinterface(&self.up()) == 4 {
                    Functions::mes(&arr!([s("You hear muffled noises from the sack")]));
                    Functions::delay_1(3).await;
                    player.message(&s("You open the sack"));
                    let percival: Npc = Functions::addnpc_world_int_int_int_int(&player.get_world(), NpcId::SIR_PERCIVAL.id(), 328, 446, TimeUnit::SECONDS.to_millis(64) as i32);
                    Functions::npcsay(player, &percival, &arr!([s("Wow thankyou"), s("I could hardly breathe in there")])).await;
                    let menu: i32 = Functions::multi_3(player, &percival, &arr!([s("How did you end up in a sack?"), s("Come with me, I shall make you a king"), s("Your father wishes to speak to you")])).await;
                    if menu == 0 {
                        Functions::npcsay(player, &percival, &arr!([s("It's a little embarrassing really"), s("After going on a long and challenging quest"), s("to retrieve the boots of arkaneeses"), s("defeating many powerful enemies on the way"), s("I fell into a goblin trap"), s("I've been kept as a slave here for the last 3 months"), s("a day or so ago, they decided it was a fun game"), s("To put me in this sack"), s("Then they forgot about me"), s("I'm now very hungry and my bones feel very stiff")])).await;
                        let menu2: i32 = Functions::multi_3(player, &percival, &arr!([s("Come with me, I shall make you a king"), s("Your father wishes to speak to you")])).await;
                        if menu2 == 0 {
                            Functions::npcsay(player, &percival, &arr!([s("What are you talking about?"), s("The king of where?")])).await;
                            Functions::say_3(player, &percival, &arr!([s("Your father is apparently someone called the fisher king")])).await;
                            self.be_his_heir(player, &percival).await;
                        } else if menu2 == 1 {
                            Functions::npcsay(player, &percival, &arr!([s("My father? you have spoken to him recently?")])).await;
                            self.be_his_heir(player, &percival).await;
                        }
                    } else if menu == 1 {
                        Functions::npcsay(player, &percival, &arr!([s("What are you talking about?"), s("The king of where?")])).await;
                        Functions::say_3(player, &percival, &arr!([s("Your father is apparently someone called the fisher king")])).await;
                        self.be_his_heir(player, &percival).await;
                    } else if menu == 2 {
                        Functions::npcsay(player, &percival, &arr!([s("My father? you have spoken to him recently?")])).await;
                        self.be_his_heir(player, &percival).await;
                    }
                } else {
                    player.message(&s("nothing interesting happens"));
                }
            }
        })
    }
    pub fn be_his_heir<'a>(&'a self, player: &'a Player, percival: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::say_3(player, percival, &arr!([s("He is dying and wishes you to be his heir")])).await;
            Functions::npcsay(player, percival, &arr!([s("I have been told that before"), s("I have not been able to find that castle again though")])).await;
            Functions::say_3(player, percival, &arr!([s("Well I do have the means to get us there - a magic whistle")])).await;
            if player.get_carried_items().has_catalog_id_2(ItemId::MAGIC_WHISTLE.id(), &Optional::of(&Some(false))) {
                Functions::mes(&arr!([s("You give a whistle to Sir Percival")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("You tell sir Percival what to do with the whistle")]));
                Functions::delay_1(3).await;
                player.get_carried_items().remove(&Item::new(ItemId::MAGIC_WHISTLE.id()));
                Functions::npcsay(player, percival, &arr!([s("Ok I will see you there then")])).await;
                player.update_quest_stage_questinterface_int(&self.up(), 5);
            } else {
                Functions::say_3(player, percival, &arr!([s("I will just go and get you one")])).await;
            }
        })
    }
}
