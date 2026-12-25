// Translated from com.openrsc.server.plugins.authentic.npcs.tutorial.FinancialAdvisor by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub FinancialAdvisor(FinancialAdvisorFields): Obj, "com.openrsc.server.plugins.authentic.npcs.tutorial.FinancialAdvisor" [TalkNpcTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| FinancialAdvisor::of(this).on_talk_npc(player, n);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| FinancialAdvisor::of(this).block_talk_npc(player, n);
    }
}

impl FinancialAdvisor {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, n, &arr!([s("Hello there"), s("I'm your designated financial advisor")])).await;
            Functions::say_3(player, n, &arr!([s("That's good because I don't have any money at the moment"), s("How do I get rich?")])).await;
            Functions::npcsay(player, n, &arr!([s("There are many different ways to make money in runescape"), s("for example certain monsters will drop a bit of loot"), s("To start with killing men and goblins might be a good idea"), s("Some higher level monsters will drop quite a lot of treasure"), s("several of runescapes skills are good money making skills"), s("two of these skills are mining and fishing"), s("there are instructors on the island who will help you with this"), s("using skills and combat to make money is a good plan"), s("because using a skill also slowly increases your level in that skill"), s("A high level in a skill opens up many more oppurtunites"), s("Some other ways of making money include taking quests and tasks"), s("You can find these by talking to certain game controlled characters"), s("Our quest advisors will tell you about this"), s("Sometimes you will find items lying around"), s("Selling these to the shops makes some money too"), s("Now continue through the next door")])).await;
            if player.get_cache().has_key(&s("tutorial")) && player.get_cache().get_int(&s("tutorial")) < 40 {
                player.get_cache().set(&s("tutorial"), 40);
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::FINANCIAL_ADVISOR.id();
    }
}
