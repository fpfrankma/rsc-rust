// Translated from com.openrsc.server.plugins.authentic.quests.free.Dorics by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Dorics(DoricsFields): Obj, "com.openrsc.server.plugins.authentic.quests.free.Dorics" [QuestInterface, TalkNpcTrigger] {
    }
    methods {
        QUEST_INTERFACE_GET_QUEST_ID: fn(&Obj) -> i32 = |this| Dorics::of(this).get_quest_id();
        QUEST_INTERFACE_GET_QUEST_NAME: fn(&Obj) -> Str = |this| Dorics::of(this).get_quest_name();
        QUEST_INTERFACE_GET_QUEST_POINTS: fn(&Obj) -> i32 = |this| Dorics::of(this).get_quest_points();
        QUEST_INTERFACE_IS_MEMBERS: fn(&Obj) -> bool = |this| Dorics::of(this).is_members();
        QUEST_INTERFACE_HANDLE_REWARD: for<'b> fn(&'b Obj, &'b Player) -> Later<'b, ()> = |this, player| Dorics::of(this).handle_reward(player);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| Dorics::of(this).on_talk_npc(player, n);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| Dorics::of(this).block_talk_npc(player, n);
    }
}

impl Dorics {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn get_quest_id(&self) -> i32 {
        return ServerConstantsQuests::DORICS_QUEST;
    }
    pub fn get_quest_name(&self) -> Str {
        return s("Doric's quest");
    }
    pub fn get_quest_points(&self) -> i32 {
        return Quest::DORICS_QUEST().get().reward().get_quest_points();
    }
    pub fn is_members(&self) -> bool {
        return false;
    }
    pub fn handle_reward<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            player.message(&s("You have completed Dorics quest"));
            let reward: QuestReward = Quest::DORICS_QUEST().get().reward();
            for xp_reward in reward.get_xp_rewards().each() {
                Functions::inc_stat(player, xp_reward.get_skill().id(), Some(xp_reward.get_base_xp()), Some(xp_reward.get_var_xp()));
            }
            Functions::inc_qp(player, Some(reward.get_quest_points()), true);
        })
    }
    pub fn doric_dialogue<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            match player.get_quest_stage_questinterface(&self.up()) {
                0 => {
                    Functions::npcsay(player, n, &arr!([s("Hello traveller, what brings you to my humble smithy?")])).await;
                    let choice: i32 = Functions::multi_3(player, n, &arr!([s("I wanted to use your anvils"), s("Mind your own business, shortstuff"), s("I was just checking out the landscape"), s("What do you make here?")])).await;
                    if choice == 0 {
                        Functions::npcsay(player, n, &arr!([s("My anvils get enough work with my own use"), s("I make amulets, it takes a lot of work."), s("If you could get me some more materials I could let you use them")])).await;
                        let choice2: i32 = Functions::multi_4(player, n, false, &arr!([s("Yes I will get you materials"), s("No, hitting rocks is for the boring people, sorry.")])).await;
                        if choice2 == 0 {
                            Functions::say_3(player, n, &arr!([s("Yes I will get you materials")])).await;
                            Functions::npcsay(player, n, &arr!([s("Well, clay is what I use more than anything. I make casts"), s("Could you get me 6 clay, and 4 copper ore and 2 iron ore please?"), s("I could pay a little, and let you use my anvils")])).await;
                            Functions::say_3(player, n, &arr!([s("Certainly, I will get them for you. goodbye")])).await;
                            player.update_quest_stage(self.get_quest_id(), 1);
                        } else if choice2 == 1 {
                            Functions::say_3(player, n, &arr!([s("No, hitting rocks is for the boring people, sorry")])).await;
                            Functions::npcsay(player, n, &arr!([s("That is your choice, nice to meet you anyway")])).await;
                        }
                    } else if choice == 1 {
                        Functions::npcsay(player, n, &arr!([s("How nice to meet someone with such pleasant manners"), s("Do come again when you need to shout at someone smaller than you")])).await;
                    } else if choice == 2 {
                        Functions::npcsay(player, n, &arr!([s("We have a fine town here, it suits us very well"), s("Please enjoy your travels. And do visit my friends in their mine")])).await;
                    } else if choice == 3 {
                        Functions::npcsay(player, n, &arr!([s("I make amulets. I am the best maker of them in Runescape")])).await;
                        Functions::say_3(player, n, &arr!([s("Do you have any to sell?")])).await;
                        Functions::npcsay(player, n, &arr!([s("Not at the moment, sorry. Try again later")])).await;
                    }
                }
                1 => {
                    Functions::npcsay(player, n, &arr!([s("Have you got my materials yet traveller?")])).await;
                    if player.get_carried_items().get_inventory().count_id(ItemId::CLAY.id()) >= 6 && player.get_carried_items().get_inventory().count_id(ItemId::COPPER_ORE.id()) >= 4 && player.get_carried_items().get_inventory().count_id(ItemId::IRON_ORE.id()) >= 2 {
                        Functions::say_3(player, n, &arr!([s("I have everything you need")])).await;
                        Functions::npcsay(player, n, &arr!([s("Many thanks, pass them here please")])).await;
                        player.message(&s("You hand the clay, copper and iron to Doric"));
                        for i in 0..6 {
                            player.get_carried_items().remove(&Item::new(ItemId::CLAY.id()));
                        }
                        for i in 0..4 {
                            player.get_carried_items().remove(&Item::new(ItemId::COPPER_ORE.id()));
                        }
                        for i in 0..2 {
                            player.get_carried_items().remove(&Item::new(ItemId::IRON_ORE.id()));
                        }
                        Functions::npcsay(player, n, &arr!([s("I can spare you some coins for your trouble")])).await;
                        player.message(&s("Doric hands you 180 coins"));
                        player.get_carried_items().get_inventory().add(&Item::new_int_int(ItemId::COINS.id(), 180));
                        Functions::npcsay(player, n, &arr!([s("Please use my anvils any time you want")])).await;
                        player.send_quest_complete(ServerConstantsQuests::DORICS_QUEST).await;
                        player.update_quest_stage(self.get_quest_id(), -1);
                    } else {
                        Functions::say_3(player, n, &arr!([s("Sorry, I don't have them all yet")])).await;
                        Functions::npcsay(player, n, &arr!([s("Not to worry, stick at it"), s("Remember I need 6 Clay, 4 Copper ore and 2 Iron ore")])).await;
                    }
                }
                -1 => {
                    Functions::npcsay(player, n, &arr!([s("Hello traveller, how is your Metalworking coming along?")])).await;
                    Functions::say_3(player, n, &arr!([s("Not too bad thanks Doric")])).await;
                    Functions::npcsay(player, n, &arr!([s("Good, the love of metal is a thing close to my heart")])).await;
                }
                _ => {}
            }
        })
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::DORIC.id() {
                self.doric_dialogue(player, n).await;
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::DORIC.id();
    }
}
