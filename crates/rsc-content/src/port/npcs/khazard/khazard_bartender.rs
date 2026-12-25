// Translated from com.openrsc.server.plugins.authentic.npcs.khazard.KhazardBartender by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub KhazardBartender(KhazardBartenderFields): Obj, "com.openrsc.server.plugins.authentic.npcs.khazard.KhazardBartender" [TalkNpcTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| KhazardBartender::of(this).on_talk_npc(player, n);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| KhazardBartender::of(this).block_talk_npc(player, n);
    }
}

impl KhazardBartender {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::KHAZARD_BARTENDER.id() {
                Functions::say_3(player, n, &arr!([s("Hello")])).await;
                Functions::npcsay(player, n, &arr!([s("Hello, what can i get you? we have all sorts of brew")])).await;
                let bar: i32 = Functions::multi_3(player, n, &arr!([s("I'll have a beer please"), s("I'd like a khali brew please"), s("Got any news?")])).await;
                if bar == 0 {
                    Functions::npcsay(player, n, &arr!([s("There you go, that's one gold coin")])).await;
                    player.get_carried_items().get_inventory().add(&Item::new(ItemId::BEER.id()));
                    player.get_carried_items().remove(&Item::new(ItemId::COINS.id()));
                } else if bar == 1 {
                    Functions::npcsay(player, n, &arr!([s("There you go"), s("No charge")])).await;
                    Functions::give(player, ItemId::KHALI_BREW.id(), 1);
                } else if bar == 2 {
                    Functions::npcsay(player, n, &arr!([s("Well have you seen the famous khazard fight arena?"), s("I've seen some grand battles in my time.."), s("Ogres, goblins, even dragons, they all come to fight"), s("The poor slaves of general khazard")])).await;
                }
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::KHAZARD_BARTENDER.id();
    }
}
