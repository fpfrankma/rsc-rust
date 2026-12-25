// Translated from com.openrsc.server.plugins.authentic.npcs.ardougne.east.BakerMerchant by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub BakerMerchant(BakerMerchantFields): AbstractShop, "com.openrsc.server.plugins.authentic.npcs.ardougne.east.BakerMerchant" [] {
        shop: Shop,
    }
    methods {
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| BakerMerchant::of(this).on_talk_npc(player, n);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| BakerMerchant::of(this).block_talk_npc(player, n);
        ABSTRACT_SHOP_GET_SHOPS: fn(&Obj, &World) -> Array<Shop> = |this, world| BakerMerchant::of(this).get_shops(world);
        ABSTRACT_SHOP_IS_MEMBERS: fn(&Obj) -> bool = |this| BakerMerchant::of(this).is_members();
        ABSTRACT_SHOP_GET_SHOP: fn(&Obj) -> Shop = |this| BakerMerchant::of(this).get_shop();
    }
}

impl BakerMerchant {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractShop::init(self);
        self.f().shop.set(Shop::new_6(false, 15000, 100, 80, 2, &arr!([Item::new_int_int(ItemId::BREAD.id(), 10), Item::new_int_int(ItemId::CAKE.id(), 3), Item::new_int_int(ItemId::CHOCOLATE_SLICE.id(), 8)])));
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, n, &arr!([player.get_text(&s("BakerMerchantGoodDay")), s("Would you like ze nice freshly baked bread"), s("Or perhaps a nice piece of cake")])).await;
            let menu: i32 = Functions::multi_3(player, n, &arr!([s("Lets see what you have"), s("No thankyou")])).await;
            if menu == 0 {
                player.set_accessing_shop(&self.f().shop.get());
                ActionSender::show_shop(player, &self.f().shop.get());
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::BAKER.id();
    }
    pub fn get_shops(&self, world: &World) -> Array<Shop> {
        return arr!([self.f().shop.get()]);
    }
    pub fn is_members(&self) -> bool {
        return true;
    }
    pub fn get_shop(&self) -> Shop {
        return self.f().shop.get();
    }
}
