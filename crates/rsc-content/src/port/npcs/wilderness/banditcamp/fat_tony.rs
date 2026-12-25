// Translated from com.openrsc.server.plugins.authentic.npcs.wilderness.banditcamp.FatTony by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub FatTony(FatTonyFields): AbstractShop, "com.openrsc.server.plugins.authentic.npcs.wilderness.banditcamp.FatTony" [] {
        shop: Shop,
    }
    methods {
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| FatTony::of(this).block_talk_npc(player, n);
        ABSTRACT_SHOP_GET_SHOPS: fn(&Obj, &World) -> Array<Shop> = |this, world| FatTony::of(this).get_shops(world);
        ABSTRACT_SHOP_IS_MEMBERS: fn(&Obj) -> bool = |this| FatTony::of(this).is_members();
        ABSTRACT_SHOP_GET_SHOP: fn(&Obj) -> Shop = |this| FatTony::of(this).get_shop();
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| FatTony::of(this).on_talk_npc(player, n);
    }
}

impl FatTony {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractShop::init(self);
        self.f().shop.set(Shop::new_6(false, 5000, 100, 60, 2, &arr!([Item::new_int_int(ItemId::PIZZA_BASE.id(), 30)])));
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::FAT_TONY.id();
    }
    pub fn get_shops(&self, world: &World) -> Array<Shop> {
        return arr!([self.f().shop.get()]);
    }
    pub fn is_members(&self) -> bool {
        return false;
    }
    pub fn get_shop(&self) -> Shop {
        return self.f().shop.get();
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, n, &arr!([s("Go away I'm very busy")])).await;
            let option: i32 = Functions::multi_3(player, n, &arr!([s("Sorry to disturb you"), s("What are you busy doing?"), s("Have you anything to sell?")])).await;
            if option == 1 {
                Functions::npcsay(player, n, &arr!([s("I'm cooking pizzas for the people in this camp"), s("Not that these louts appreciate my gourmet cooking")])).await;
                let sub_option: i32 = Functions::multi_3(player, n, &arr!([s("So what is a gourmet chef doing cooking for bandits?"), s("Can I have some pizza too?"), s("Okay, I'll leave you to it")])).await;
                if sub_option == 0 {
                    Functions::npcsay(player, n, &arr!([s("Well I'm an outlaw"), s("I was accused of giving the king food poisoning"), s("The thought of it - I think he just drank to much wine that night"), s("I had to flee the kingdom of Misthalin"), s("The bandits give me refuge here as long as I cook for them")])).await;
                    let remaining_option: i32 = Functions::multi_3(player, n, &arr!([s("Can I have some pizza too?"), s("Okay, I'll leave you to it")])).await;
                    if remaining_option == 0 {
                        self.wants_pizza(n, player).await;
                    } else if remaining_option == 1 {
                    }
                } else if sub_option == 1 {
                    self.wants_pizza(n, player).await;
                }
            } else if option == 2 {
                Functions::npcsay(player, n, &arr!([s("Well I guess I can sell you some half made pizzas")])).await;
                player.set_accessing_shop(&self.f().shop.get());
                ActionSender::show_shop(player, &self.f().shop.get());
            }
        })
    }
    pub fn wants_pizza<'a>(&'a self, n: &'a Npc, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, n, &arr!([s("Well this pizza is really meant to be for the bandits"), s("I guess I could sell you some pizza bases though")])).await;
            let next_option: i32 = Functions::multi_3(player, n, &arr!([s("Yes, Okay"), s("Oh if I have to pay I don't want any")])).await;
            if next_option == 0 {
                player.set_accessing_shop(&self.f().shop.get());
                ActionSender::show_shop(player, &self.f().shop.get());
            }
        })
    }
}
