// Translated from com.openrsc.server.plugins.authentic.npcs.entrana.HighPriestOfEntrana by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub HighPriestOfEntrana(HighPriestOfEntranaFields): Obj, "com.openrsc.server.plugins.authentic.npcs.entrana.HighPriestOfEntrana" [TalkNpcTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| HighPriestOfEntrana::of(this).on_talk_npc(player, n);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| HighPriestOfEntrana::of(this).block_talk_npc(player, n);
    }
}

impl HighPriestOfEntrana {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn entrana_priest_dialogue<'a>(player: &'a Player, n: &'a Npc, c_id: i32) -> Later<'a, ()> {
        Box::pin(async move {
            let mut n = n.clone();
            if c_id == -1 {
                Functions::npcsay(player, &n, &arr!([s("Many greetings welcome to our fair island")])).await;
                if player.get_quest_stage(ServerConstantsQuests::THE_HOLY_GRAIL) >= 2 {
                    Functions::say_3(player, &n, &arr!([s("Hello, I am in search of the holy grail")])).await;
                    Functions::npcsay(player, &n, &arr!([s("The object of which you speak did once pass through holy entrana"), s("I know not where it is now"), s("Nor do I really care")])).await;
                    n = Functions::ifnearvisnpc(player, NpcId::CRONE.id(), 20);
                    if !n.is_null() {
                        Functions::npcsay(player, &n, &arr!([s("Wait!"), s("Did you say the grail?"), s("You are a grail knight yes?"), s("Well you'd better hurry, a fisher king is in pain")])).await;
                        Functions::say_3(player, &n, &arr!([s("Well I would but I don't know where I am going")])).await;
                        Functions::npcsay(player, &n, &arr!([s("Go to where the six heads face"), s("blow the whistle and away you go")])).await;
                        if player.get_quest_stage(ServerConstantsQuests::THE_HOLY_GRAIL) == 2 {
                            player.update_quest_stage(ServerConstantsQuests::THE_HOLY_GRAIL, 3);
                        }
                        let menu: i32 = Functions::multi_3(player, &n, &arr!([s("What are the six heads?"), s("What's a fisher king?"), s("Ok I will go searching"), s("What do you mean by the whistle?")])).await;
                        if menu == 0 {
                            HighPriestOfEntrana::entrana_priest_dialogue(player, &n, HighPriestOfEntranaEntranaPriest::sixHeads).await;
                        } else if menu == 1 {
                            HighPriestOfEntrana::entrana_priest_dialogue(player, &n, HighPriestOfEntranaEntranaPriest::fisherKing).await;
                        } else if menu == 3 {
                            HighPriestOfEntrana::entrana_priest_dialogue(player, &n, HighPriestOfEntranaEntranaPriest::whistle).await;
                        }
                    }
                    return;
                } else {
                    Functions::npcsay(player, &n, &arr!([s("enjoy your stay hear"), s("May it be spiritually uplifting")])).await;
                }
            }
            match c_id {
                HighPriestOfEntranaEntranaPriest::fisherKing => {
                    Functions::npcsay(player, &n, &arr!([s("The fisher king is the owner and slave of the grail")])).await;
                    Functions::say_3(player, &n, &arr!([s("What are the four heads?")])).await;
                }
                HighPriestOfEntranaEntranaPriest::sixHeads => {
                    Functions::npcsay(player, &n, &arr!([s("The six  stone heads have appeared just recently in the world"), s("They all face the point of realm crossing"), s("Find where two of the heads face"), s("And you should be able to pinpoint where it is")])).await;
                    let m: i32 = Functions::multi_4(player, &n, false, &arr!([s("What's a fisher king?"), s("Ok I will go searching"), s("What do you mean by the whistle?"), s("the point of realm crossing?")])).await;
                    if m == 0 {
                        Functions::say_3(player, &n, &arr!([s("What's a fisher king?")])).await;
                        HighPriestOfEntrana::entrana_priest_dialogue(player, &n, HighPriestOfEntranaEntranaPriest::fisherKing).await;
                    } else if m == 1 {
                        Functions::say_3(player, &n, &arr!([s("Ok I will go searching")])).await;
                    } else if m == 2 {
                        Functions::say_3(player, &n, &arr!([s("What do you mean by the whistle?")])).await;
                        HighPriestOfEntrana::entrana_priest_dialogue(player, &n, HighPriestOfEntranaEntranaPriest::whistle).await;
                    } else if m == 3 {
                        Functions::say_3(player, &n, &arr!([s("The point of realm crossing")])).await;
                        Functions::npcsay(player, &n, &arr!([s("The realm of the fisher king is not quite of this reality"), s("It is of a reality very close to ours though"), s("Where it's easiest to cross that is a point of realm crossing")])).await;
                    }
                }
                HighPriestOfEntranaEntranaPriest::whistle => {
                    Functions::npcsay(player, &n, &arr!([s("You don't know about the whistles yet?"), s("the whistles are easy"), s("You will need one to get to and from the fisher king's realm"), s("they reside in a haunted manor house in Misthalin"), s("though you may not perceive them unless you carry something"), s("From the realm of the fisher king")])).await;
                    let m1: i32 = Functions::multi_4(player, &n, false, &arr!([s("What are the four heads?"), s("What's a fisher king?"), s("Ok I will go searching")])).await;
                    if m1 == 0 {
                        Functions::say_3(player, &n, &arr!([s("What are the six heads?")])).await;
                        HighPriestOfEntrana::entrana_priest_dialogue(player, &n, HighPriestOfEntranaEntranaPriest::sixHeads).await;
                    } else if m1 == 1 {
                        Functions::say_3(player, &n, &arr!([s("What's a fisher king?")])).await;
                        HighPriestOfEntrana::entrana_priest_dialogue(player, &n, HighPriestOfEntranaEntranaPriest::fisherKing).await;
                    } else if m1 == 2 {
                        Functions::say_3(player, &n, &arr!([s("Ok I will go searching")])).await;
                    }
                }
                _ => {}
            }
        })
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::HIGH_PRIEST_OF_ENTRANA.id() {
                HighPriestOfEntrana::entrana_priest_dialogue(player, n, -1).await;
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::HIGH_PRIEST_OF_ENTRANA.id();
    }
}

class! {
    pub HighPriestOfEntranaEntranaPriest(HighPriestOfEntranaEntranaPriestFields): Obj, "com.openrsc.server.plugins.authentic.npcs.entrana.HighPriestOfEntrana$EntranaPriest" [] {
        outer: HighPriestOfEntrana,
    }
    methods {
    }
}

impl HighPriestOfEntranaEntranaPriest {
    pub const fisherKing: i32 = 0;
    pub const sixHeads: i32 = 1;
    pub const whistle: i32 = 2;
    pub fn new(outer: &HighPriestOfEntrana) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.init();
        this
    }
    pub fn init(&self) {
    }
}
