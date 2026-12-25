// Translated from com.openrsc.server.plugins.authentic.npcs.barbarian.Barbarians by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Barbarians(BarbariansFields): Obj, "com.openrsc.server.plugins.authentic.npcs.barbarian.Barbarians" [TalkNpcTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| Barbarians::of(this).block_talk_npc(player, n);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| Barbarians::of(this).on_talk_npc(player, n);
    }
}

impl Barbarians {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::BARBARIAN.id() || n.get_id() == NpcId::GUNTHOR_THE_BRAVE.id();
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::say_3(player, n, &arr!([s("Hello")])).await;
            let random_diag: i32 = DataConversions::random(0, 11);
            if random_diag == 0 {
                Functions::npcsay(player, n, &arr!([s("Go away"), s("This is our village")])).await;
            } else if random_diag == 1 {
                Functions::npcsay(player, n, &arr!([s("Hello")])).await;
            } else if random_diag == 2 {
                Functions::npcsay(player, n, &arr!([s("Wanna fight?")])).await;
                n.start_combat(player);
            } else if random_diag == 3 {
                Functions::npcsay(player, n, &arr!([s("Who are you?")])).await;
                Functions::say_3(player, n, &arr!([s("I'm a bold adventurer")])).await;
                Functions::npcsay(player, n, &arr!([s("You don't look very strong")])).await;
            } else if random_diag == 4 {
                player.message(&s("The barbarian grunts"));
            } else if random_diag == 5 {
                Functions::npcsay(player, n, &arr!([s("Good day, my dear fellow")])).await;
            } else if random_diag == 6 {
                Functions::npcsay(player, n, &arr!([s("ug")])).await;
            } else if random_diag == 7 {
                Functions::npcsay(player, n, &arr!([s("I'm a little busy right now"), s("We're getting ready for our next barbarian raid")])).await;
            } else if random_diag == 8 {
                Functions::npcsay(player, n, &arr!([s("Beer?")])).await;
            } else if random_diag == 9 {
                player.message(&s("The barbarian ignores you"));
            } else if random_diag == 10 {
                Functions::npcsay(player, n, &arr!([s("Grr")])).await;
            } else if random_diag == 11 {
                Functions::npcsay(player, n, &arr!([s("Bones?")])).await;
                player.message(&s("The barbarian gives you some bones"));
                Functions::give(player, ItemId::BONES.id(), 1);
                Functions::say_3(player, n, &arr!([s("Err, thanks")])).await;
            }
        })
    }
}
