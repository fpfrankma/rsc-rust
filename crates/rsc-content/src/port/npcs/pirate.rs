// Translated from com.openrsc.server.plugins.authentic.npcs.Pirate by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Pirate(PirateFields): Obj, "com.openrsc.server.plugins.authentic.npcs.Pirate" [TalkNpcTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| Pirate::of(this).block_talk_npc(player, n);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| Pirate::of(this).on_talk_npc(player, n);
    }
}

impl Pirate {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return Functions::in_array_object_objects(&n.get_id().obj(), &arr!([NpcId::PIRATE_LVL27.id().obj(), NpcId::PIRATE_LVL30.id().obj()]));
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            let mood: i32 = DataConversions::get_random().below(25);
            Functions::say_3(player, n, &arr!([s("Hello")])).await;
            if mood == 0 {
                Functions::npcsay(player, n, &arr!([s("shiver me timbers")])).await;
            } else if mood == 1 {
                Functions::npcsay(player, n, &arr!([s("I'm the scourge of the seven seas")])).await;
            } else if mood == 2 {
                Functions::npcsay(player, n, &arr!([s("Arrrh ye lily livered landlubber")])).await;
            } else if mood == 3 {
                Functions::npcsay(player, n, &arr!([s("Ahoy there")])).await;
            } else if mood == 4 {
                Functions::npcsay(player, n, &arr!([s("Avast me hearties")])).await;
            } else if mood == 5 {
                Functions::npcsay(player, n, &arr!([s("Arrh, I be in search of buried treasure")])).await;
            } else if mood == 6 {
                Functions::npcsay(player, n, &arr!([s("Arrh be off with ye")])).await;
            } else if mood == 7 {
                Functions::npcsay(player, n, &arr!([s("A pox on ye")])).await;
            } else if mood == 8 {
                Functions::npcsay(player, n, &arr!([s("Keel haul them I say")])).await;
            } else if mood == 9 {
                Functions::npcsay(player, n, &arr!([s("Yo ho ho me hearties")])).await;
            } else if mood == 10 {
                Functions::npcsay(player, n, &arr!([s("Splice the mainbrace")])).await;
            } else if mood == 11 {
                Functions::npcsay(player, n, &arr!([s("Avast behind")])).await;
            } else if mood == 12 {
                Functions::npcsay(player, n, &arr!([s("Arrh ye scury sea dog")])).await;
            } else if mood == 13 {
                Functions::npcsay(player, n, &arr!([s("3 days at port for resupply then out on the high sea")])).await;
            } else if mood == 14 {
                Functions::npcsay(player, n, &arr!([s("Yo ho ho and bottle of alchopop")])).await;
            } else if mood == 15 {
                Functions::npcsay(player, n, &arr!([s("Batton down the hatches there's a storm a brewin")])).await;
            } else if mood == 16 {
                Functions::npcsay(player, n, &arr!([s("I think ye'll be taking a long walk off a short plank")])).await;
                n.start_combat(player);
            } else if mood == 17 {
                Functions::npcsay(player, n, &arr!([s("Arrh")])).await;
            } else if mood == 18 {
                Functions::npcsay(player, n, &arr!([s("Good day to you my dear sir")])).await;
            } else if mood == 19 {
                Functions::npcsay(player, n, &arr!([s("Yo ho ho and a bottle of a rum")])).await;
            } else if mood == 20 {
                Functions::npcsay(player, n, &arr!([s("Great blackbeard's beard")])).await;
            } else if mood == 21 {
                Functions::npcsay(player, n, &arr!([s("Arrh I'll keel haul ye")])).await;
            } else if mood == 22 {
                Functions::npcsay(player, n, &arr!([s("Arrh arrh")])).await;
            } else if mood == 23 {
                Functions::npcsay(player, n, &arr!([s("Man overboard")])).await;
            } else if mood == 24 {
                Functions::npcsay(player, n, &arr!([s("avast behind")])).await;
                Functions::say_3(player, n, &arr!([s("I'm not that fat")])).await;
            }
        })
    }
}
