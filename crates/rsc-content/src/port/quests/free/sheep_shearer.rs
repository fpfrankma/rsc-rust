// Translated from com.openrsc.server.plugins.authentic.quests.free.SheepShearer by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub SheepShearer(SheepShearerFields): Obj, "com.openrsc.server.plugins.authentic.quests.free.SheepShearer" [QuestInterface, TalkNpcTrigger] {
    }
    methods {
        QUEST_INTERFACE_GET_QUEST_ID: fn(&Obj) -> i32 = |this| SheepShearer::of(this).get_quest_id();
        QUEST_INTERFACE_GET_QUEST_NAME: fn(&Obj) -> Str = |this| SheepShearer::of(this).get_quest_name();
        QUEST_INTERFACE_GET_QUEST_POINTS: fn(&Obj) -> i32 = |this| SheepShearer::of(this).get_quest_points();
        QUEST_INTERFACE_IS_MEMBERS: fn(&Obj) -> bool = |this| SheepShearer::of(this).is_members();
        QUEST_INTERFACE_HANDLE_REWARD: for<'b> fn(&'b Obj, &'b Player) -> Later<'b, ()> = |this, player| SheepShearer::of(this).handle_reward(player);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| SheepShearer::of(this).on_talk_npc(player, n);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| SheepShearer::of(this).block_talk_npc(player, n);
    }
}

impl SheepShearer {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn get_quest_id(&self) -> i32 {
        return ServerConstantsQuests::SHEEP_SHEARER;
    }
    pub fn get_quest_name(&self) -> Str {
        return s("Sheep shearer");
    }
    pub fn get_quest_points(&self) -> i32 {
        return Quest::SHEEP_SHEARER().get().reward().get_quest_points();
    }
    pub fn is_members(&self) -> bool {
        return false;
    }
    pub fn handle_reward<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            player.get_carried_items().get_inventory().add(&Item::new_int_int(ItemId::COINS.id(), 60));
            player.message(&s("Well done you have completed the sheep shearer quest"));
            let reward: QuestReward = Quest::SHEEP_SHEARER().get().reward();
            for xp_reward in reward.get_xp_rewards().each() {
                Functions::inc_stat(player, xp_reward.get_skill().id(), Some(xp_reward.get_base_xp()), Some(xp_reward.get_var_xp()));
            }
            Functions::inc_qp(player, Some(reward.get_quest_points()), true);
        })
    }
    pub fn fred_dialogue<'a>(&'a self, player: &'a Player, n: &'a Npc, c_id: i32) -> Later<'a, ()> {
        Box::pin(async move {
            if c_id == -1 {
                match player.get_quest_stage_questinterface(&self.up()) {
                    0 => {
                        Functions::npcsay(player, n, &arr!([s("What are you doing on my land?"), s("You're not the one who keeps leaving all my gates open?"), s("And letting out all my sheep?")])).await;
                        let choice: i32 = Functions::multi_3(player, n, &arr!([s("I'm looking for a quest"), s("I'm looking for something to kill"), s("I'm lost")])).await;
                        if choice == 0 {
                            Functions::npcsay(player, n, &arr!([s("You're after a quest, you say?"), s("Actually I could do with a bit of help"), s("My sheep are getting mighty woolly"), s("If you could shear them"), s("And while your at it spin the wool for me too"), s("Yes, that's it. Bring me 20 balls of wool"), s("And I'm sure I could sort out some sort of payment"), s("Of course, there's the small matter of the thing")])).await;
                            let choice1: i32 = Functions::multi_3(player, n, &arr!([s("Yes okay. I can do that"), s("That doesn't sound a very exciting quest"), s("What do you mean, the thing?")])).await;
                            if choice1 == 0 {
                                Functions::npcsay(player, n, &arr!([s("Ok I'll see you when you have some wool")])).await;
                                player.update_quest_stage(self.get_quest_id(), 1);
                            } else if choice1 == 1 {
                                Functions::npcsay(player, n, &arr!([s("Well what do you expect if you ask a farmer for a quest?"), s("Now are you going to help me or not?")])).await;
                                let choice2: i32 = Functions::multi_3(player, n, &arr!([s("Yes okay. I can do that"), s("No I'll give it a miss")])).await;
                                if choice2 == 0 {
                                    Functions::npcsay(player, n, &arr!([s("Ok I'll see you when you have some wool")])).await;
                                    player.update_quest_stage(self.get_quest_id(), 1);
                                }
                            } else if choice1 == 2 {
                                Functions::npcsay(player, n, &arr!([s("I wouldn't worry about it"), s("Something ate all the previous shearers"), s("They probably got unlucky"), s("So are you going to help me?")])).await;
                                let choice2: i32 = Functions::multi_3(player, n, &arr!([s("Yes okay. I can do that"), s("Erm I'm a bit worried about this thing")])).await;
                                if choice2 == 0 {
                                    Functions::npcsay(player, n, &arr!([s("Ok I'll see you when you have some wool")])).await;
                                    player.get_cache().set(&s("sheep_shearer_wool_count"), 0);
                                    player.update_quest_stage(self.get_quest_id(), 1);
                                } else if choice2 == 1 {
                                    Functions::npcsay(player, n, &arr!([s("I'm sure it's nothing to worry about"), s("It's possible the other shearers aren't dead at all"), s("And are just hiding in the woods or something")])).await;
                                    Functions::say_3(player, n, &arr!([s("I'm not convinced")])).await;
                                }
                            }
                        } else if choice == 1 {
                            self.fred_dialogue(player, n, SheepShearerFred::KILL).await;
                        } else if choice == 2 {
                            self.fred_dialogue(player, n, SheepShearerFred::LOST).await;
                        }
                    }
                    1 => {
                        Functions::npcsay(player, n, &arr!([s("How are you doing getting those balls of wool?")])).await;
                        let mut total_wool: i32 = 0;
                        let mut wool_count: i32 = player.get_carried_items().get_inventory().count_id(ItemId::BALL_OF_WOOL.id());
                        if player.get_cache().has_key(&s("sheep_shearer_wool_count")) {
                            total_wool = player.get_cache().get_int(&s("sheep_shearer_wool_count"));
                            if total_wool + wool_count > 20 {
                                wool_count = 20 - total_wool;
                                total_wool = 20;
                            } else {
                                total_wool = wool_count + total_wool;
                            }
                        } else {
                            player.get_cache().set(&s("sheep_shearer_wool_count"), 0);
                            if wool_count > 20 {
                                wool_count = 20;
                                total_wool = 20;
                            } else if wool_count < 0 {
                                wool_count = 0;
                            } else {
                                total_wool = wool_count;
                            }
                        }
                        if wool_count > 0 {
                            Functions::say_3(player, n, &arr!([s("I have some")])).await;
                            Functions::npcsay(player, n, &arr!([s("Give em here then")])).await;
                            {
                                let mut i: i32 = 0;
                                while i < wool_count {
                                    player.get_carried_items().remove(&Item::new(ItemId::BALL_OF_WOOL.id()));
                                    Functions::mes(&arr!([s("You give Fred a ball of wool")]));
                                    Functions::delay_1(4).await;
                                    i += 1;
                                }
                            }
                            if total_wool >= 20 {
                                Functions::say_3(player, n, &arr!([s("Thats all of them")])).await;
                                Functions::npcsay(player, n, &arr!([s("I guess I'd better pay you then")])).await;
                                player.message(&s("The farmer hands you some coins"));
                                player.send_quest_complete(ServerConstantsQuests::SHEEP_SHEARER).await;
                                player.update_quest_stage(self.get_quest_id(), -1);
                                player.get_cache().remove(&s("sheep_shearer_wool_count"));
                            } else {
                                Functions::say_3(player, n, &arr!([s("That's all I've got so far")])).await;
                                player.get_cache().set(&s("sheep_shearer_wool_count"), total_wool);
                                Functions::npcsay(player, n, &arr!([s("I need more before I can pay you")])).await;
                                Functions::say_3(player, n, &arr!([s("Ok I'll work on it")])).await;
                            }
                        } else if player.get_carried_items().has_catalog_id_2(ItemId::WOOL.id(), &Optional::of(&Some(false))) {
                            Functions::say_3(player, n, &arr!([s("Well I've got some wool"), s("I've not managed to make it into a ball though")])).await;
                            Functions::npcsay(player, n, &arr!([s("Well go find a spinning wheel then"), s("And get spinning")])).await;
                        } else {
                            Functions::say_3(player, n, &arr!([s("I haven't got any at the moment")])).await;
                            Functions::npcsay(player, n, &arr!([s("Ah well at least you haven't been eaten")])).await;
                        }
                    }
                    -1 => {
                        Functions::npcsay(player, n, &arr!([s("What are you doing on my land?")])).await;
                        let choice3: i32 = Functions::multi_3(player, n, &arr!([s("I'm looking for something to kill"), s("I'm lost")])).await;
                        if choice3 == 0 {
                            self.fred_dialogue(player, n, SheepShearerFred::KILL).await;
                        } else if choice3 == 1 {
                            self.fred_dialogue(player, n, SheepShearerFred::LOST).await;
                        }
                    }
                    _ => {}
                }
            }
            match c_id {
                SheepShearerFred::KILL => {
                    Functions::npcsay(player, n, &arr!([s("What on my land?"), s("Leave my livestock alone you scoundrel")])).await;
                }
                SheepShearerFred::LOST => {
                    Functions::npcsay(player, n, &arr!([s("How can you be lost?"), s("Just follow the road east and south"), s("You'll end up in Lumbridge fairly quickly")])).await;
                }
                _ => {}
            }
        })
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::FRED_THE_FARMER.id() {
                self.fred_dialogue(player, n, -1).await;
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::FRED_THE_FARMER.id();
    }
}

class! {
    pub SheepShearerFred(SheepShearerFredFields): Obj, "com.openrsc.server.plugins.authentic.quests.free.SheepShearer$Fred" [] {
        outer: SheepShearer,
    }
    methods {
    }
}

impl SheepShearerFred {
    pub const KILL: i32 = 0;
    pub const LOST: i32 = 1;
    pub fn new(outer: &SheepShearer) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.init();
        this
    }
    pub fn init(&self) {
    }
}
