// Translated from com.openrsc.server.plugins.authentic.quests.free.CooksAssistant by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub CooksAssistant(CooksAssistantFields): Obj, "com.openrsc.server.plugins.authentic.quests.free.CooksAssistant" [QuestInterface, TalkNpcTrigger] {
    }
    methods {
        QUEST_INTERFACE_GET_QUEST_ID: fn(&Obj) -> i32 = |this| CooksAssistant::of(this).get_quest_id();
        QUEST_INTERFACE_GET_QUEST_NAME: fn(&Obj) -> Str = |this| CooksAssistant::of(this).get_quest_name();
        QUEST_INTERFACE_GET_QUEST_POINTS: fn(&Obj) -> i32 = |this| CooksAssistant::of(this).get_quest_points();
        QUEST_INTERFACE_IS_MEMBERS: fn(&Obj) -> bool = |this| CooksAssistant::of(this).is_members();
        QUEST_INTERFACE_HANDLE_REWARD: for<'b> fn(&'b Obj, &'b Player) -> Later<'b, ()> = |this, player| CooksAssistant::of(this).handle_reward(player);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| CooksAssistant::of(this).on_talk_npc(player, n);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| CooksAssistant::of(this).block_talk_npc(player, n);
    }
}

impl CooksAssistant {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn get_quest_id(&self) -> i32 {
        return ServerConstantsQuests::COOKS_ASSISTANT;
    }
    pub fn get_quest_name(&self) -> Str {
        return s("Cook's assistant");
    }
    pub fn get_quest_points(&self) -> i32 {
        return Quest::COOKS_ASSISTANT().get().reward().get_quest_points();
    }
    pub fn is_members(&self) -> bool {
        return false;
    }
    pub fn handle_reward<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            player.message(&s("Well done. You have completed the cook's assistant quest"));
            let reward: QuestReward = Quest::COOKS_ASSISTANT().get().reward();
            for xp_reward in reward.get_xp_rewards().each() {
                Functions::inc_stat(player, xp_reward.get_skill().id(), Some(xp_reward.get_base_xp()), Some(xp_reward.get_var_xp()));
            }
            Functions::inc_qp(player, Some(reward.get_quest_points()), true);
        })
    }
    pub fn cook_dialogue<'a>(&'a self, player: &'a Player, n: &'a Npc, c_id: i32) -> Later<'a, ()> {
        Box::pin(async move {
            if c_id == -1 {
                match player.get_quest_stage_questinterface(&self.up()) {
                    0 => {
                        Functions::npcsay(player, n, &arr!([s("What am I to do?")])).await;
                        let choice: i32 = Functions::multi_3(player, n, &arr!([s("What's wrong?"), s("Well you could give me all your money"), s("You don't look very happy"), s("Nice hat")])).await;
                        if choice == 0 {
                            self.cook_dialogue(player, n, CooksAssistantCook::TERRIBLE_MESS).await;
                        } else if choice == 1 {
                            Functions::npcsay(player, n, &arr!([s("HaHa very funny")])).await;
                        } else if choice == 2 {
                            Functions::npcsay(player, n, &arr!([s("No, i'm not")])).await;
                            let choice2: i32 = Functions::multi_3(player, n, &arr!([s("What's wrong?"), s("I'd take the rest of the day off if I were you")])).await;
                            if choice2 == 0 {
                                self.cook_dialogue(player, n, CooksAssistantCook::TERRIBLE_MESS).await;
                            } else if choice2 == 1 {
                                Functions::npcsay(player, n, &arr!([s("No, that's the worst thing I could do - I'd get in terrible trouble")])).await;
                                Functions::say_3(player, n, &arr!([s("What's wrong?")])).await;
                                self.cook_dialogue(player, n, CooksAssistantCook::TERRIBLE_MESS).await;
                            }
                        } else if choice == 3 {
                            Functions::npcsay(player, n, &arr!([s("Err thank you -it's a pretty ordinary cooks hat really")])).await;
                        }
                    }
                    1 => {
                        Functions::npcsay(player, n, &arr!([s("How are you getting on with finding the ingredients?")])).await;
                        if player.get_carried_items().has_catalog_id(ItemId::EGG.id()) && player.get_carried_items().has_catalog_id(ItemId::POT_OF_FLOUR.id()) && player.get_carried_items().has_catalog_id(ItemId::MILK.id()) {
                            Functions::say_3(player, n, &arr!([s("I now have everything you need for your cake"), s("Milk, flour, and an egg!")])).await;
                            Functions::npcsay(player, n, &arr!([s("I am saved thankyou!")])).await;
                            Functions::mes(&arr!([s("You give some milk, an egg and some flour to the cook")]));
                            Functions::delay_1(3).await;
                            player.get_carried_items().remove(&Item::new(ItemId::EGG.id()));
                            player.get_carried_items().remove(&Item::new(ItemId::POT_OF_FLOUR.id()));
                            player.get_carried_items().remove(&Item::new(ItemId::MILK.id()));
                            player.send_quest_complete(ServerConstantsQuests::COOKS_ASSISTANT).await;
                            player.update_quest_stage(self.get_quest_id(), -1);
                        } else if player.get_carried_items().has_catalog_id(ItemId::EGG.id()) || player.get_carried_items().has_catalog_id(ItemId::POT_OF_FLOUR.id()) || player.get_carried_items().has_catalog_id(ItemId::MILK.id()) {
                            Functions::say_3(player, n, &arr!([s("I have found some of the things you asked for:")])).await;
                            if player.get_carried_items().has_catalog_id(ItemId::MILK.id()) {
                                Functions::say_3(player, n, &arr!([s("I have some milk")])).await;
                            }
                            if player.get_carried_items().has_catalog_id(ItemId::POT_OF_FLOUR.id()) {
                                Functions::say_3(player, n, &arr!([s("I have some flour")])).await;
                            }
                            if player.get_carried_items().has_catalog_id(ItemId::EGG.id()) {
                                Functions::say_3(player, n, &arr!([s("I have an egg")])).await;
                            }
                            Functions::npcsay(player, n, &arr!([s("Great, but can you get the other ingredients as well?"), s("You still need to find")])).await;
                            if !player.get_carried_items().has_catalog_id(ItemId::MILK.id()) {
                                Functions::npcsay(player, n, &arr!([s("Some milk")])).await;
                            }
                            if !player.get_carried_items().has_catalog_id(ItemId::POT_OF_FLOUR.id()) {
                                Functions::npcsay(player, n, &arr!([s("Some flour")])).await;
                            }
                            if !player.get_carried_items().has_catalog_id(ItemId::EGG.id()) {
                                Functions::npcsay(player, n, &arr!([s("An egg")])).await;
                            }
                            Functions::say_3(player, n, &arr!([s("OK I'll try and find that for you")])).await;
                        } else {
                            Functions::say_3(player, n, &arr!([s("I'm afraid I don't have any yet!")])).await;
                            Functions::npcsay(player, n, &arr!([s("Oh dear oh dear!"), s("I need flour, eggs, and milk"), s("Without them I am doomed!")])).await;
                        }
                    }
                    -1 => {
                        Functions::npcsay(player, n, &arr!([s("Hello friend, how is the adventuring going?")])).await;
                        let choice4: i32 = Functions::multi_3(player, n, &arr!([s("I am getting strong and mighty"), s("I keep on dying"), s("Nice hat"), s("Can I use your range?")])).await;
                        if choice4 == 0 {
                            Functions::npcsay(player, n, &arr!([s("Glad to hear it")])).await;
                        } else if choice4 == 1 {
                            Functions::npcsay(player, n, &arr!([s("Ah well at least you keep coming back to life!")])).await;
                        } else if choice4 == 2 {
                            Functions::npcsay(player, n, &arr!([s("Err thank you -it's a pretty ordinary cooks hat really")])).await;
                        } else if choice4 == 3 {
                            Functions::npcsay(player, n, &arr!([s("Go ahead"), s("It's a very good range"), s("It's easier to use than most other ranges")])).await;
                        }
                    }
                    _ => {}
                }
            } else if c_id == CooksAssistantCook::TERRIBLE_MESS {
                Functions::npcsay(player, n, &arr!([s("Ooh dear I'm in a terrible mess"), s("It's the duke's birthday today"), s("I'm meant to be making him a big cake for this evening"), s("Unfortunately, I've forgotten to buy some of the ingredients"), s("I'll never get them in time now"), s("I don't suppose you could help me?")])).await;
                let choice: i32 = Functions::multi_3(player, n, &arr!([s("Yes, I'll help you"), s("No, I don't feel like it. Maybe later")])).await;
                if choice == 0 {
                    Functions::npcsay(player, n, &arr!([s("Oh thank you, thank you"), s("I need milk, eggs and flour"), s("I'd be very grateful if you can get them to me")])).await;
                    player.update_quest_stage(self.get_quest_id(), 1);
                } else if choice == 1 {
                    Functions::npcsay(player, n, &arr!([s("OK, suit yourself")])).await;
                }
            }
        })
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::COOK.id() {
                self.cook_dialogue(player, n, -1).await;
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::COOK.id();
    }
}

class! {
    pub CooksAssistantCook(CooksAssistantCookFields): Obj, "com.openrsc.server.plugins.authentic.quests.free.CooksAssistant$Cook" [] {
        outer: CooksAssistant,
    }
    methods {
    }
}

impl CooksAssistantCook {
    pub const TERRIBLE_MESS: i32 = 0;
    pub fn new(outer: &CooksAssistant) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.init();
        this
    }
    pub fn init(&self) {
    }
}
