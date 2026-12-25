// Translated from com.openrsc.server.plugins.authentic.quests.members.DruidicRitual by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub DruidicRitual(DruidicRitualFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.DruidicRitual" [QuestInterface, TalkNpcTrigger, OpBoundTrigger, UseLocTrigger] {
    }
    methods {
        QUEST_INTERFACE_GET_QUEST_ID: fn(&Obj) -> i32 = |this| DruidicRitual::of(this).get_quest_id();
        QUEST_INTERFACE_GET_QUEST_NAME: fn(&Obj) -> Str = |this| DruidicRitual::of(this).get_quest_name();
        QUEST_INTERFACE_GET_QUEST_POINTS: fn(&Obj) -> i32 = |this| DruidicRitual::of(this).get_quest_points();
        QUEST_INTERFACE_IS_MEMBERS: fn(&Obj) -> bool = |this| DruidicRitual::of(this).is_members();
        QUEST_INTERFACE_HANDLE_REWARD: for<'b> fn(&'b Obj, &'b Player) -> Later<'b, ()> = |this, player| DruidicRitual::of(this).handle_reward(player);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, npc| DruidicRitual::of(this).block_talk_npc(player, npc);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, npc| DruidicRitual::of(this).on_talk_npc(player, npc);
        OP_BOUND_TRIGGER_BLOCK_OP_BOUND: fn(&Obj, &Player, &GameObject, Option<i32>) -> bool = |this, player, obj, click| DruidicRitual::of(this).block_op_bound(player, obj, click);
        OP_BOUND_TRIGGER_ON_OP_BOUND: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, Option<i32>) -> Later<'b, ()> = |this, player, obj, click| DruidicRitual::of(this).on_op_bound(player, obj, click);
        USE_LOC_TRIGGER_BLOCK_USE_LOC: fn(&Obj, &Player, &GameObject, &Item) -> bool = |this, player, obj, item| DruidicRitual::of(this).block_use_loc(player, obj, item);
        USE_LOC_TRIGGER_ON_USE_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Item) -> Later<'b, ()> = |this, player, obj, item| DruidicRitual::of(this).on_use_loc(player, obj, item);
    }
}

impl DruidicRitual {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn get_quest_id(&self) -> i32 {
        return ServerConstantsQuests::DRUIDIC_RITUAL;
    }
    pub fn get_quest_name(&self) -> Str {
        return s("Druidic ritual (members)");
    }
    pub fn get_quest_points(&self) -> i32 {
        return Quest::DRUIDIC_RITUAL().get().reward().get_quest_points();
    }
    pub fn is_members(&self) -> bool {
        return true;
    }
    pub fn handle_reward<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            player.message(&s("Well done you have completed the druidic ritual quest"));
            let reward: QuestReward = Quest::DRUIDIC_RITUAL().get().reward();
            Functions::inc_qp(player, Some(reward.get_quest_points()), true);
            for xp_reward in reward.get_xp_rewards().each() {
                Functions::inc_stat(player, xp_reward.get_skill().id(), Some(xp_reward.get_base_xp()), Some(xp_reward.get_var_xp()));
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, npc: &Npc) -> bool {
        return npc.get_id() == NpcId::KAQEMEEX.id() || npc.get_id() == NpcId::SANFEW.id();
    }
    pub fn kaqemeex_dialogue<'a>(&'a self, player: &'a Player, npc: &'a Npc, c_id: i32) -> Later<'a, ()> {
        Box::pin(async move {
            if c_id == -1 {
                match player.get_quest_stage_questinterface(&self.up()) {
                    0 => {
                        RuneScript::npcsay(&arr!([s("What brings you to our holy Monument")])).await;
                        let first: i32 = RuneScript::multi(&arr!([s("Who are you?"), s("I'm in search of a quest"), s("Did you build this?")])).await;
                        if first == 0 {
                            RuneScript::npcsay(&arr!([s("We are the druids of Guthix"), s("We worship our God at our famous stone circles")])).await;
                            let third: i32 = RuneScript::multi_2(false, &arr!([s("What about the stone circle full of dark wizards?"), s("So whats so good about Guthix"), s("Well I'll be on my way now")])).await;
                            if third == 0 {
                                RuneScript::say(&arr!([s("What about the stone circle full of dark wizards?")])).await;
                                self.kaqemeex_dialogue(player, npc, DruidicRitualkaqemeex::STONE_CIRCLE).await;
                            } else if third == 1 {
                                RuneScript::say(&arr!([s("So what's so good abou Guthix?")])).await;
                                RuneScript::npcsay(&arr!([s("Guthix is very important to this world"), s("He is the God of nature and balance"), s("He is in the trees and he is in the rock")])).await;
                            } else if third == 2 {
                                RuneScript::say(&arr!([s("Well I'll be on my way now")])).await;
                                self.kaqemeex_dialogue(player, npc, DruidicRitualkaqemeex::ON_MY_WAY_NOW).await;
                            }
                        } else if first == 1 {
                            self.kaqemeex_dialogue(player, npc, DruidicRitualkaqemeex::SEARCH_OF_QUEST).await;
                        } else if first == 2 {
                            RuneScript::npcsay(&arr!([s("Well I didn't build it personally"), s("Our forebearers did"), s("The first druids of Guthix built many stone circles 800 years ago"), s("Only 2 that we know of remain"), s("And this is the only 1 we can use any more")])).await;
                            let second: i32 = RuneScript::multi(&arr!([s("What about the stone circle full of dark wizards?"), s("I'm in search of a quest"), s("Well I'll be on my way now")])).await;
                            if second == 0 {
                                self.kaqemeex_dialogue(player, npc, DruidicRitualkaqemeex::STONE_CIRCLE).await;
                            } else if second == 1 {
                                self.kaqemeex_dialogue(player, npc, DruidicRitualkaqemeex::SEARCH_OF_QUEST).await;
                            } else if second == 2 {
                                self.kaqemeex_dialogue(player, npc, DruidicRitualkaqemeex::ON_MY_WAY_NOW).await;
                            }
                        }
                    }
                    1 | 2 => {
                        RuneScript::say(&arr!([s("Hello again")])).await;
                        RuneScript::npcsay(&arr!([s("You need to speak to Sanfew in the village south of here"), s("To continue with your quest")])).await;
                    }
                    3 => {
                        RuneScript::npcsay(&arr!([s("I've heard you were very helpful to Sanfew")])).await;
                        RuneScript::npcsay(&arr!([s("I will teach you the herblaw you need to know now")])).await;
                        player.send_quest_complete(ServerConstantsQuests::DRUIDIC_RITUAL).await;
                    }
                    -1 => {
                        RuneScript::npcsay(&arr!([s("Hello how is the herblaw going?")])).await;
                        let end_menu: i32 = RuneScript::multi(&arr!([s("Very well thankyou"), s("I need more practice at it")])).await;
                        if end_menu == 0 {
                        } else if end_menu == 1 {
                        }
                    }
                    _ => {}
                }
            }
            match c_id {
                DruidicRitualkaqemeex::SEARCH_OF_QUEST => {
                    RuneScript::npcsay(&arr!([s("I think I may have a worthwhile quest for you actually"), s("I don't know if you are familair withe the stone circle south of Varrock")])).await;
                    self.kaqemeex_dialogue(player, npc, DruidicRitualkaqemeex::STONE_CIRCLE).await;
                }
                DruidicRitualkaqemeex::STONE_CIRCLE => {
                    RuneScript::npcsay(&arr!([s("That used to be our stone circle"), s("Unfortunatley  many years ago dark wizards cast a wicked spell on it"), s("Corrupting it for their own evil purposes"), s("and making it useless for us"), s("We need someone who will go on a quest for us"), s("to help us purify the circle of Varrock")])).await;
                    let four: i32 = RuneScript::multi_2(false, &arr!([s("Ok, I will try and help"), s("No that doesn't sound very interesting"), s("So is there anything in this for me?")])).await;
                    if four == 0 {
                        RuneScript::say(&arr!([s("Ok I will try and help")])).await;
                        RuneScript::npcsay(&arr!([s("Ok go and speak to our Elder druid, Sanfew"), s("He lives in our village to the south of here"), s("He knows better what we need than I")])).await;
                        player.update_quest_stage(self.get_quest_id(), 1);
                    } else if four == 1 {
                        RuneScript::say(&arr!([s("No that doesn't sound very interesting")])).await;
                        RuneScript::npcsay(&arr!([s("Well suit yourself, we'll have to find someone else")])).await;
                    } else if four == 2 {
                        RuneScript::say(&arr!([s("So is there anything in this for me?")])).await;
                        RuneScript::npcsay(&arr!([s("We are skilled in the art of herblaw"), s("We can teach you some of our skill if you complete your quest")])).await;
                        let five: i32 = RuneScript::multi_2(false, &arr!([s("Ok, I will try and help"), s("No that doesn't sound very interesting")])).await;
                        if five == 0 {
                            RuneScript::say(&arr!([s("Ok I will try and help")])).await;
                            RuneScript::npcsay(&arr!([s("Ok go and speak to our Elder druid, Sanfew")])).await;
                            player.update_quest_stage(self.get_quest_id(), 1);
                        } else if five == 1 {
                            RuneScript::say(&arr!([s("No that doesn't sound very interesting")])).await;
                            RuneScript::npcsay(&arr!([s("Well suit yourself, we'll have to find someone else")])).await;
                        }
                    }
                }
                DruidicRitualkaqemeex::ON_MY_WAY_NOW => {
                    RuneScript::npcsay(&arr!([s("good bye")])).await;
                }
                _ => {}
            }
        })
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, npc: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if npc.get_id() == NpcId::KAQEMEEX.id() {
                self.kaqemeex_dialogue(player, npc, -1).await;
            } else if npc.get_id() == NpcId::SANFEW.id() {
                let mut first: i32 = 0;
                match player.get_quest_stage_questinterface(&self.up()) {
                    0 => {
                        RuneScript::npcsay(&arr!([s("What can I do for you young 'un?")])).await;
                        first = RuneScript::multi(&arr!([s("I've heard you druids might be able to teach me herblaw"), s("Actually I don't need to speak to you")])).await;
                        if first == 0 {
                            RuneScript::npcsay(&arr!([s("You should go to speak to kaqemeex"), s("He is probably our best teacher of herblaw at the moment"), s("I believe he is at our stone circle to the north of here")])).await;
                        } else if first == 1 {
                            RuneScript::mes(&arr!([s("Sanfew grunts")]));
                            RuneScript::delay_1(3).await;
                        }
                    }
                    1 => {
                        RuneScript::npcsay(&arr!([s("What can I do for you young 'un?")])).await;
                        first = RuneScript::multi(&arr!([s("I've been sent to help purify the varrock stone circle"), s("Actually I don't need to speak to you")])).await;
                        if first == 0 {
                            RuneScript::npcsay(&arr!([s("Well what I'm struggling with"), s("Is the meats I needed for the sacrifice to Guthix"), s("I need the raw meat from 4 different animals"), s("Which all need to be dipped in the cauldron of thunder")])).await;
                            let second: i32 = RuneScript::multi_2(false, &arr!([s("Where can I find this cauldron?"), s("Ok I'll do that then")])).await;
                            if second == 0 {
                                RuneScript::say(&arr!([s("Where can I find this cauldron")])).await;
                                RuneScript::npcsay(&arr!([s("It is in the mysterious underground halls"), s("which are somewhere in the woods to the south of here")])).await;
                                player.update_quest_stage(self.get_quest_id(), 2);
                            } else if second == 1 {
                                RuneScript::say(&arr!([s("Ok I'll do that then")])).await;
                                player.update_quest_stage(self.get_quest_id(), 2);
                            }
                        } else if first == 1 {
                            RuneScript::mes(&arr!([s("Sanfew grunts")]));
                            RuneScript::delay_1(3).await;
                        }
                    }
                    2 => {
                        RuneScript::npcsay(&arr!([s("Have you got what I need yet?")])).await;
                        if player.get_carried_items().has_catalog_id_2(ItemId::ENCHANTED_CHICKEN_MEAT.id(), &Optional::of(&Some(false))) && player.get_carried_items().has_catalog_id_2(ItemId::ENCHANTED_BEAR_MEAT.id(), &Optional::of(&Some(false))) && player.get_carried_items().has_catalog_id_2(ItemId::ENCHANTED_RAT_MEAT.id(), &Optional::of(&Some(false))) && player.get_carried_items().has_catalog_id_2(ItemId::ENCHANTED_BEEF.id(), &Optional::of(&Some(false))) {
                            RuneScript::say(&arr!([s("Yes I have everything")])).await;
                            RuneScript::mes(&arr!([s("You give the meats to Sanfew")]));
                            RuneScript::delay_1(3).await;
                            player.get_carried_items().remove(&Item::new(ItemId::ENCHANTED_CHICKEN_MEAT.id()));
                            player.get_carried_items().remove(&Item::new(ItemId::ENCHANTED_BEAR_MEAT.id()));
                            player.get_carried_items().remove(&Item::new(ItemId::ENCHANTED_RAT_MEAT.id()));
                            player.get_carried_items().remove(&Item::new(ItemId::ENCHANTED_BEEF.id()));
                            RuneScript::npcsay(&arr!([s("thank you, that has brought us much closer to reclaiming our stone circle"), s("Now go and talk to kaqemeex"), s("He will show you what you need to know about herblaw")])).await;
                            player.update_quest_stage(self.get_quest_id(), 3);
                        } else {
                            RuneScript::say(&arr!([s("no not yet")])).await;
                            let menu: i32 = RuneScript::multi(&arr!([s("What was I meant to be doing again?"), s("I'll get on with it")])).await;
                            if menu == 0 {
                                RuneScript::npcsay(&arr!([s("I need the raw meat from 4 different animals"), s("Which all need to be dipped in the cauldron of thunder")])).await;
                                let second_menu: i32 = RuneScript::multi_2(false, &arr!([s("Where can I find this cauldron?"), s("Ok I'll do that then")])).await;
                                if second_menu == 0 {
                                    RuneScript::say(&arr!([s("Where can I find this cauldron")])).await;
                                    RuneScript::npcsay(&arr!([s("It is in the mysterious underground halls"), s("which are somewhere in the woods to the south of here")])).await;
                                } else if second_menu == 1 {
                                    RuneScript::say(&arr!([s("Ok I'll do that then")])).await;
                                }
                            } else if menu == 1 {
                            }
                        }
                    }
                    3 | -1 => {
                        RuneScript::npcsay(&arr!([s("What can I do for you young 'un?")])).await;
                        let final_menu: i32 = RuneScript::multi(&arr!([s("Have you any more work for me, to help reclaim the circle?"), s("Actually I don't need to speak to you")])).await;
                        if final_menu == 0 {
                            RuneScript::npcsay(&arr!([s("Not at the moment"), s("I need to make some more preparations myself now")])).await;
                        } else if final_menu == 1 {
                            RuneScript::mes(&arr!([s("Sanfew grunts")]));
                            RuneScript::delay_1(3).await;
                        }
                    }
                    _ => {}
                }
            }
        })
    }
    pub fn block_op_bound(&self, player: &Player, obj: &GameObject, click: Option<i32>) -> bool {
        return obj.get_id() == 63 && obj.get_y() == 3332 || obj.get_id() == 64 && (obj.get_y() == 3336 || obj.get_y() == 3332);
    }
    pub fn on_op_bound<'a>(&'a self, player: &'a Player, obj: &'a GameObject, click: Option<i32>) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == 63 && obj.get_y() == 3332 {
                let suit: Npc = player.get_world().get_npc_5(NpcId::SUIT_OF_ARMOUR.id(), 374, 374, 3330, 3334);
                if !suit.is_null() && !(player.get_x() <= 373) {
                    player.message(&s("Suddenly the suit of armour comes to life!"));
                    suit.set_chasing(player);
                } else {
                    Functions::do_door(obj, player);
                }
            } else if obj.get_id() == 64 && (obj.get_y() == 3336 || obj.get_y() == 3332) {
                Functions::do_door(obj, player);
            }
        })
    }
    pub fn block_use_loc(&self, player: &Player, obj: &GameObject, item: &Item) -> bool {
        return obj.get_id() == 236 && (item.get_catalog_id() == ItemId::RAW_CHICKEN.id() || item.get_catalog_id() == ItemId::RAW_RAT_MEAT.id() || item.get_catalog_id() == ItemId::RAW_BEEF.id() || item.get_catalog_id() == ItemId::RAW_BEAR_MEAT.id());
    }
    pub fn on_use_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == 236 && (item.get_catalog_id() == ItemId::RAW_CHICKEN.id() || item.get_catalog_id() == ItemId::RAW_RAT_MEAT.id() || item.get_catalog_id() == ItemId::RAW_BEEF.id() || item.get_catalog_id() == ItemId::RAW_BEAR_MEAT.id()) {
                if player.get_quest_stage_questinterface(&self.up()) <= 0 {
                    player.player_server_message(MessageType::QUEST, &s("Nothing interesting happens"));
                    return;
                }
                if item.get_catalog_id() == ItemId::RAW_CHICKEN.id() {
                    RuneScript::mes(&arr!([s("You dip the chicken in the cauldron")]));
                    RuneScript::delay_1(3).await;
                    player.get_carried_items().remove(&Item::new(ItemId::RAW_CHICKEN.id()));
                    RuneScript::give(ItemId::ENCHANTED_CHICKEN_MEAT.id(), 1);
                } else if item.get_catalog_id() == ItemId::RAW_BEAR_MEAT.id() {
                    RuneScript::mes(&arr!([s("You dip the bear meat in the cauldron")]));
                    RuneScript::delay_1(3).await;
                    player.get_carried_items().remove(&Item::new(ItemId::RAW_BEAR_MEAT.id()));
                    RuneScript::give(ItemId::ENCHANTED_BEAR_MEAT.id(), 1);
                } else if item.get_catalog_id() == ItemId::RAW_RAT_MEAT.id() {
                    RuneScript::mes(&arr!([s("You dip the rat meat in the cauldron")]));
                    RuneScript::delay_1(3).await;
                    player.get_carried_items().remove(&Item::new(ItemId::RAW_RAT_MEAT.id()));
                    RuneScript::give(ItemId::ENCHANTED_RAT_MEAT.id(), 1);
                } else if item.get_catalog_id() == ItemId::RAW_BEEF.id() {
                    RuneScript::mes(&arr!([s("You dip the beef in the cauldron")]));
                    RuneScript::delay_1(3).await;
                    player.get_carried_items().remove(&Item::new(ItemId::RAW_BEEF.id()));
                    RuneScript::give(ItemId::ENCHANTED_BEEF.id(), 1);
                }
            }
        })
    }
}

class! {
    pub DruidicRitualkaqemeex(DruidicRitualkaqemeexFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.DruidicRitual$kaqemeex" [] {
        outer: DruidicRitual,
    }
    methods {
    }
}

impl DruidicRitualkaqemeex {
    pub const STONE_CIRCLE: i32 = 0;
    pub const ON_MY_WAY_NOW: i32 = 1;
    pub const SEARCH_OF_QUEST: i32 = 2;
    pub fn new(outer: &DruidicRitual) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.init();
        this
    }
    pub fn init(&self) {
    }
}
