// Translated from com.openrsc.server.plugins.authentic.npcs.khazard.Docky by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Docky(DockyFields): Obj, "com.openrsc.server.plugins.authentic.npcs.khazard.Docky" [TalkNpcTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| Docky::of(this).on_talk_npc(player, n);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| Docky::of(this).block_talk_npc(player, n);
    }
}

impl Docky {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::DOCKY.id() {
                Functions::say_3(player, n, &arr!([s("hello there")])).await;
                Functions::npcsay(player, n, &arr!([s("ah hoy there, wanting"), s("to travel on the beatiful"), s("lady valentine are we")])).await;
                let menu: i32 = Functions::multi_3(player, n, &arr!([s("not really, just looking around"), s("where are you travelling to")])).await;
                if menu == 0 {
                    Functions::npcsay(player, n, &arr!([s("o.k land lover")])).await;
                } else if menu == 1 {
                    Functions::npcsay(player, n, &arr!([s("we sail direct to Birmhaven port"), s("it really is a speedy crossing"), s("so would you like to come"), s("it cost's 30 gold coin's")])).await;
                    let travel: i32 = Functions::multi_4(player, n, false, &arr!([s("no thankyou"), s("ok")])).await;
                    if travel == 0 {
                        Functions::say_3(player, n, &arr!([s("no thankyou")])).await;
                    } else if travel == 1 {
                        Functions::say_3(player, n, &arr!([s("Ok")])).await;
                        if Functions::ifheld_3(player, ItemId::COINS.id(), 30) {
                            Functions::mes(&arr!([s("You pay 30 gold")]));
                            Functions::delay_1(3).await;
                            player.get_carried_items().remove(&Item::new_int_int(ItemId::COINS.id(), 30));
                            Functions::mes(&arr!([s("You board the ship")]));
                            Functions::delay_1(5).await;
                            player.teleport(467, 647);
                            Functions::delay_1(3).await;
                            player.message(&s("The ship arrives at Port Birmhaven"));
                        } else {
                            Functions::say_3(player, n, &arr!([s("Oh dear I don't seem to have enough money")])).await;
                        }
                    }
                }
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::DOCKY.id();
    }
}
