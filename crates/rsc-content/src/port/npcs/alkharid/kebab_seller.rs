// Translated from com.openrsc.server.plugins.authentic.npcs.alkharid.KebabSeller by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub KebabSeller(KebabSellerFields): Obj, "com.openrsc.server.plugins.authentic.npcs.alkharid.KebabSeller" [TalkNpcTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| KebabSeller::of(this).on_talk_npc(player, n);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| KebabSeller::of(this).block_talk_npc(player, n);
    }
}

impl KebabSeller {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            let mut options: Array<Str> = null();
            Functions::npcsay(player, n, &arr!([s("Would you like to buy a nice kebab?"), s("Only 1 gold")])).await;
            if player.get_quest_stage(ServerConstantsQuests::FAMILY_CREST) <= 2 || player.get_quest_stage(ServerConstantsQuests::FAMILY_CREST) >= 5 {
                options = arr!([s("I think I'll give it a miss"), s("Yes please")]);
            } else {
                options = arr!([s("I think I'll give it a miss"), s("Yes please"), s("I'm in search of a man named adam fitzharmon")]);
            }
            let option: i32 = Functions::multi_3(player, n, &options).await;
            if option == 0 {
            } else if option == 1 {
                if player.get_carried_items().remove(&Item::new(ItemId::COINS.id())) != -1 {
                    player.message(&s("You buy a kebab"));
                    Functions::give(player, ItemId::KEBAB.id(), 1);
                } else {
                    Functions::say_3(player, n, &arr!([s("Oops I forgot to bring any money with me")])).await;
                    Functions::npcsay(player, n, &arr!([s("Come back when you have some")])).await;
                }
            } else if option == 2 {
                Functions::npcsay(player, n, &arr!([s("I haven't seen him"), s("I'm sure if he's been to Al Kharid recently"), s("Someone around here will have seen him though")])).await;
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::KEBAB_SELLER.id();
    }
}
