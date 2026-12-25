// Translated from com.openrsc.server.plugins.authentic.npcs.tutorial.QuestAdvisor by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub QuestAdvisor(QuestAdvisorFields): Obj, "com.openrsc.server.plugins.authentic.npcs.tutorial.QuestAdvisor" [TalkNpcTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| QuestAdvisor::of(this).on_talk_npc(player, n);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| QuestAdvisor::of(this).block_talk_npc(player, n);
    }
}

impl QuestAdvisor {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, n, &arr!([s("Greetings traveller"), s("If you're interested in a bit of adventure"), s("I can recommend going on a good quest"), s("There are many secrets to be unconvered"), s("And wrongs to be set right"), s("If you talk to the various characters in the game"), s("Some of them will give you quests")])).await;
            Functions::say_3(player, n, &arr!([s("What sort of quests are there to do?")])).await;
            Functions::npcsay(player, n, &arr!([s("If you select the bar graph in the menu bar"), s("And then select the quests tabs"), s("You will see a list of quests"), s("quests you have completed will show up in green"), s("You can only do each quest once")])).await;
            let menu: i32 = Functions::multi_4(player, n, false, &arr!([s("Thank you for the advice"), s("Can you recommend any quests?")])).await;
            if menu == 0 {
                Functions::say_3(player, n, &arr!([s("thank you for the advice")])).await;
                Functions::npcsay(player, n, &arr!([s("good questing traveller")])).await;
                if player.get_cache().has_key(&s("tutorial")) && player.get_cache().get_int(&s("tutorial")) < 65 {
                    player.get_cache().set(&s("tutorial"), 65);
                }
            } else if menu == 1 {
                Functions::say_3(player, n, &arr!([s("Can you recommend any quests?")])).await;
                Functions::npcsay(player, n, &arr!([s("Well I hear the cook in Lumbridge castle is having some problems"), s("When you get to Lumbridge, go into the castle there"), s("Find the cook and have a chat with him")])).await;
                Functions::say_3(player, n, &arr!([s("Okay thanks for the advice")])).await;
                if player.get_cache().has_key(&s("tutorial")) && player.get_cache().get_int(&s("tutorial")) < 65 {
                    player.get_cache().set(&s("tutorial"), 65);
                }
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::QUEST_ADVISOR.id();
    }
}
