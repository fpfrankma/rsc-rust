// Translated from com.openrsc.server.plugins.authentic.npcs.shilo.Serevel by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Serevel(SerevelFields): Obj, "com.openrsc.server.plugins.authentic.npcs.shilo.Serevel" [TalkNpcTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| Serevel::of(this).on_talk_npc(player, n);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| Serevel::of(this).block_talk_npc(player, n);
    }
}

impl Serevel {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::SEREVEL.id() {
                Functions::say_3(player, n, &arr!([s("Hello")])).await;
                Functions::npcsay(player, n, &arr!([s("Hello Bwana."), s("Are you interested in buying a ticket for the 'Lady of the Waves'?"), s("It's a ship that can take you to either Port Sarim or Khazard Port"), s("The ship lies west of Shilo Village and south of Cairn Island."), s("The tickets cost 100 Gold Pieces."), s("Would you like to purchase a ticket Bwana?")])).await;
                let menu: i32 = Functions::multi_3(player, n, &arr!([s("Yes, that sounds great!"), s("No thanks.")])).await;
                if menu == 0 {
                    if Functions::ifheld_3(player, ItemId::COINS.id(), 100) {
                        player.get_carried_items().remove(&Item::new_int_int(ItemId::COINS.id(), 100));
                        Functions::npcsay(player, n, &arr!([s("Great, nice doing business with you.")])).await;
                        Functions::give(player, ItemId::SHIP_TICKET.id(), 1);
                    } else {
                        Functions::npcsay(player, n, &arr!([s("Sorry Bwana, you don't have enough money."), s("Come back when you have 100 Gold Pieces.")])).await;
                    }
                } else if menu == 1 {
                    Functions::npcsay(player, n, &arr!([s("Fair enough Bwana, let me know if you change your mind.")])).await;
                }
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::SEREVEL.id();
    }
}
