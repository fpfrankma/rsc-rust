// Translated from com.openrsc.server.plugins.authentic.npcs.varrock.DancingDonkeyInnBartender by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub DancingDonkeyInnBartender(DancingDonkeyInnBartenderFields): Obj, "com.openrsc.server.plugins.authentic.npcs.varrock.DancingDonkeyInnBartender" [TalkNpcTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| DancingDonkeyInnBartender::of(this).block_talk_npc(player, n);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| DancingDonkeyInnBartender::of(this).on_talk_npc(player, n);
    }
}

impl DancingDonkeyInnBartender {
    #[allow(non_snake_case)]
    pub fn BARTENDER() -> &'static Field<i32> {
        static_field!(i32 = NpcId::BARTENDER_EAST_VARROCK.id())
    }
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == DancingDonkeyInnBartender::BARTENDER().get();
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == DancingDonkeyInnBartender::BARTENDER().get() {
                Functions::say_3(player, n, &arr!([s("hello")])).await;
                Functions::npcsay(player, n, &arr!([s("good day to you, brave adventurer"), s("can i get you a refreshing beer")])).await;
                let menu: i32 = Functions::multi_3(player, n, &arr!([s("yes please"), s("no thanks"), s("how much?")])).await;
                if menu == 0 {
                    self.buy_beer(player, n).await;
                } else if menu == 1 {
                    Functions::npcsay(player, n, &arr!([s("let me know if you change your mind")])).await;
                } else if menu == 2 {
                    Functions::npcsay(player, n, &arr!([s("two gold pieces a pint"), s("so, what do you say?")])).await;
                    let sub_menu: i32 = Functions::multi_3(player, n, &arr!([s("yes please"), s("no thanks")])).await;
                    if sub_menu == 0 {
                        self.buy_beer(player, n).await;
                    } else if sub_menu == 1 {
                        Functions::npcsay(player, n, &arr!([s("let me know if you change your mind")])).await;
                    }
                }
            }
        })
    }
    pub fn buy_beer<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, n, &arr!([s("ok then, that's two gold coins please")])).await;
            if Functions::ifheld_3(player, ItemId::COINS.id(), 2) {
                player.message(&s("you give two coins to the barman"));
                player.get_carried_items().remove(&Item::new_int_int(ItemId::COINS.id(), 2));
                player.message(&s("he gives you a cold beer"));
                Functions::give(player, ItemId::BEER.id(), 1);
                Functions::npcsay(player, n, &arr!([s("cheers")])).await;
                Functions::say_3(player, n, &arr!([s("cheers")])).await;
            } else {
                player.message(&s("you don't have enough gold"));
            }
        })
    }
}
