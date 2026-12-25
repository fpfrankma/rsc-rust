// Translated from com.openrsc.server.plugins.authentic.npcs.brimhaven.CharlieTheCook by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub CharlieTheCook(CharlieTheCookFields): Obj, "com.openrsc.server.plugins.authentic.npcs.brimhaven.CharlieTheCook" [TalkNpcTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| CharlieTheCook::of(this).on_talk_npc(player, n);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| CharlieTheCook::of(this).block_talk_npc(player, n);
    }
}

impl CharlieTheCook {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::CHARLIE_THE_COOK.id() {
                Functions::npcsay(player, n, &arr!([s("Hey what are you doing round here")])).await;
                let menu: i32 = Functions::multi_3(player, n, &arr!([s("I'm looking for a gherkin"), s("I'm a fellow member of the phoenix gang"), s("Just exploring")])).await;
                if menu == 0 {
                    self.fellow_phoenix(player, n).await;
                } else if menu == 1 {
                    self.fellow_phoenix(player, n).await;
                } else if menu == 2 {
                    Functions::npcsay(player, n, &arr!([s("This kitchen isn't for exploring"), s("It's a private establishment, now get out")])).await;
                }
            }
        })
    }
    pub fn fellow_phoenix<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, n, &arr!([s("Aha a fellow phoenix"), s("What brings you to Brimhaven?")])).await;
            let menu2: i32 = Functions::multi_3(player, n, &arr!([s("Sun, sand and the fresh sea air"), s("I want to steal Scarface Pete's candlesticks")])).await;
            if menu2 == 0 {
                Functions::npcsay(player, n, &arr!([s("Well they are some things we have here yes")])).await;
            } else if menu2 == 1 {
                Functions::npcsay(player, n, &arr!([s("Ah yes the candlesticks"), s("Our progress hasn't been amazing on that front"), s("Though we can help you a bit"), s("The setting up of this restaurant is the start of things"), s("We have a secret door out of the back of here"), s("It leads through the back of Mr Olbor's garden"), s("At the other side of Olbor's garden is an old side entrance"), s("To Scarface Pete's mansion"), s("It seems to have been blocked off from the rest of the mansion"), s("We can't find a way through, we're sure it must be of some use though")])).await;
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::CHARLIE_THE_COOK.id();
    }
}
