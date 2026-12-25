// Translated from com.openrsc.server.plugins.authentic.quests.free.ImpCatcher by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub ImpCatcher(ImpCatcherFields): Obj, "com.openrsc.server.plugins.authentic.quests.free.ImpCatcher" [QuestInterface, TalkNpcTrigger] {
    }
    methods {
        QUEST_INTERFACE_GET_QUEST_ID: fn(&Obj) -> i32 = |this| ImpCatcher::of(this).get_quest_id();
        QUEST_INTERFACE_GET_QUEST_NAME: fn(&Obj) -> Str = |this| ImpCatcher::of(this).get_quest_name();
        QUEST_INTERFACE_GET_QUEST_POINTS: fn(&Obj) -> i32 = |this| ImpCatcher::of(this).get_quest_points();
        QUEST_INTERFACE_IS_MEMBERS: fn(&Obj) -> bool = |this| ImpCatcher::of(this).is_members();
        QUEST_INTERFACE_HANDLE_REWARD: for<'b> fn(&'b Obj, &'b Player) -> Later<'b, ()> = |this, player| ImpCatcher::of(this).handle_reward(player);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| ImpCatcher::of(this).on_talk_npc(player, n);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| ImpCatcher::of(this).block_talk_npc(player, n);
    }
}

impl ImpCatcher {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn get_quest_id(&self) -> i32 {
        return ServerConstantsQuests::IMP_CATCHER;
    }
    pub fn get_quest_name(&self) -> Str {
        return s("Imp catcher");
    }
    pub fn get_quest_points(&self) -> i32 {
        return Quest::IMP_CATCHER().get().reward().get_quest_points();
    }
    pub fn is_members(&self) -> bool {
        return false;
    }
    pub fn handle_reward<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            player.message(&s("Well done. You have completed the Imp catcher quest"));
            let reward: QuestReward = Quest::IMP_CATCHER().get().reward();
            for xp_reward in reward.get_xp_rewards().each() {
                Functions::inc_stat(player, xp_reward.get_skill().id(), Some(xp_reward.get_base_xp()), Some(xp_reward.get_var_xp()));
            }
            Functions::inc_qp(player, Some(reward.get_quest_points()), true);
        })
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::WIZARD_MIZGOG.id() {
                if player.get_quest_stage_questinterface(&self.up()) == 1 {
                    Functions::npcsay(player, n, &arr!([s("So how are you doing finding my beads?")])).await;
                    if !player.get_carried_items().has_catalog_id_2(ItemId::RED_BEAD.id(), &Optional::of(&Some(false))) && !player.get_carried_items().has_catalog_id_2(ItemId::YELLOW_BEAD.id(), &Optional::of(&Some(false))) && !player.get_carried_items().has_catalog_id_2(ItemId::BLACK_BEAD.id(), &Optional::of(&Some(false))) && !player.get_carried_items().has_catalog_id_2(ItemId::WHITE_BEAD.id(), &Optional::of(&Some(false))) {
                        Functions::say_3(player, n, &arr!([s("I've not found any yet")])).await;
                        Functions::npcsay(player, n, &arr!([s("Well get on with it"), s("I've lost a white bead, a red bead, a black bead and a yellow bead"), s("Go kill some imps")])).await;
                        return;
                    }
                    if player.get_carried_items().has_catalog_id_2(ItemId::RED_BEAD.id(), &Optional::of(&Some(false))) && player.get_carried_items().has_catalog_id_2(ItemId::YELLOW_BEAD.id(), &Optional::of(&Some(false))) && player.get_carried_items().has_catalog_id_2(ItemId::BLACK_BEAD.id(), &Optional::of(&Some(false))) && player.get_carried_items().has_catalog_id_2(ItemId::WHITE_BEAD.id(), &Optional::of(&Some(false))) {
                        Functions::say_3(player, n, &arr!([s("I've got all four beads"), s("It was hard work I can tell you")])).await;
                        Functions::npcsay(player, n, &arr!([s("Give them here and I'll sort out a reward")])).await;
                        Functions::mes(&arr!([s("You give four coloured beads to Wizard Mizgog")]));
                        Functions::delay_1(3).await;
                        player.get_carried_items().remove(&Item::new(ItemId::RED_BEAD.id()));
                        player.get_carried_items().remove(&Item::new(ItemId::YELLOW_BEAD.id()));
                        player.get_carried_items().remove(&Item::new(ItemId::BLACK_BEAD.id()));
                        player.get_carried_items().remove(&Item::new(ItemId::WHITE_BEAD.id()));
                        Functions::npcsay(player, n, &arr!([s("Here's you're reward then"), s("An Amulet of accuracy")])).await;
                        Functions::mes(&arr!([s("The Wizard hands you an amulet")]));
                        Functions::delay_1(3).await;
                        Functions::give(player, ItemId::AMULET_OF_ACCURACY.id(), 1);
                        player.send_quest_complete(ServerConstantsQuests::IMP_CATCHER).await;
                    } else if player.get_carried_items().has_catalog_id_2(ItemId::RED_BEAD.id(), &Optional::of(&Some(false))) || player.get_carried_items().has_catalog_id_2(ItemId::YELLOW_BEAD.id(), &Optional::of(&Some(false))) || player.get_carried_items().has_catalog_id_2(ItemId::BLACK_BEAD.id(), &Optional::of(&Some(false))) || player.get_carried_items().has_catalog_id_2(ItemId::WHITE_BEAD.id(), &Optional::of(&Some(false))) {
                        Functions::say_3(player, n, &arr!([s("I have found some of your beads")])).await;
                        Functions::npcsay(player, n, &arr!([s("Come back when you have them all"), s("The four colours of beads I need"), s("Are red,yellow,black and white"), s("Go chase some imps")])).await;
                    }
                    return;
                } else if player.get_quest_stage_questinterface(&self.up()) == 0 {
                    Functions::npcsay(player, n, &arr!([s("Hello there")])).await;
                    let choice: i32 = Functions::multi_3(player, n, &arr!([s("Give me a quest!"), s("Most of your friends are pretty quiet aren't they?")])).await;
                    if choice == 0 {
                        Functions::npcsay(player, n, &arr!([s("Give me a quest what?")])).await;
                        let choice2: i32 = Functions::multi_3(player, n, &arr!([s("Give me a quest please"), s("Give me a quest or else"), s("Just stop messing around and give me a quest")])).await;
                        if choice2 == 0 {
                            Functions::npcsay(player, n, &arr!([s("Well seeing as you asked nicely"), s("I could do with some help"), s("The wizard Grayzag next door decided he didn't like me"), s("So he cast of spell of summoning"), s("And summoned hundreds of little imps"), s("These imps stole all sorts of my things"), s("Most of these things I don't really care about"), s("They're just eggs and balls of string and things"), s("But they stole my 4 magical beads"), s("There was a red one, a yellow one, a black one and a white one"), s("These imps have now spread out all over the kingdom"), s("Could you get my beads back for me")])).await;
                            Functions::say_3(player, n, &arr!([s("I'll try")])).await;
                            player.update_quest_stage(ServerConstantsQuests::IMP_CATCHER, 1);
                        } else if choice2 == 1 {
                            Functions::npcsay(player, n, &arr!([s("Or else what? You'll attack me?"), s("Hahaha")])).await;
                        } else if choice2 == 2 {
                            Functions::npcsay(player, n, &arr!([s("Ah now you're assuming I have one to give")])).await;
                        }
                    } else if choice == 1 {
                        Functions::npcsay(player, n, &arr!([s("Yes they've mostly got their heads in the clouds"), s("Thinking about magic")])).await;
                    }
                } else if player.get_quest_stage_questinterface(&self.up()) == -1 {
                    Functions::say_3(player, n, &arr!([s("Most of your friends are pretty quiet aren't they?")])).await;
                    Functions::npcsay(player, n, &arr!([s("Yes they've mostly got their heads in the clouds"), s("Thinking about magic")])).await;
                    let choice: i32 = Functions::multi_3(player, n, &arr!([s("Got any more quests?"), s("Most of your friends are pretty quiet aren't they?")])).await;
                    if choice == 0 {
                        Functions::npcsay(player, n, &arr!([s("No Everything is good with the world today")])).await;
                    } else if choice == 1 {
                        Functions::npcsay(player, n, &arr!([s("Yes they've mostly got their heads in the clouds"), s("Thinking about magic")])).await;
                    }
                }
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::WIZARD_MIZGOG.id();
    }
}
