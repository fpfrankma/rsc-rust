// Translated from com.openrsc.server.plugins.authentic.npcs.karamja.ZamboRum by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub ZamboRum(ZamboRumFields): AbstractShop, "com.openrsc.server.plugins.authentic.npcs.karamja.ZamboRum" [] {
        shop: Shop,
    }
    methods {
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| ZamboRum::of(this).block_talk_npc(player, n);
        ABSTRACT_SHOP_GET_SHOPS: fn(&Obj, &World) -> Array<Shop> = |this, world| ZamboRum::of(this).get_shops(world);
        ABSTRACT_SHOP_IS_MEMBERS: fn(&Obj) -> bool = |this| ZamboRum::of(this).is_members();
        ABSTRACT_SHOP_GET_SHOP: fn(&Obj) -> Shop = |this| ZamboRum::of(this).get_shop();
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| ZamboRum::of(this).on_talk_npc(player, n);
    }
}

impl ZamboRum {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractShop::init(self);
        self.f().shop.set(Shop::new_6(false, 25000, 100, 70, 2, &arr!([Item::new_int_int(ItemId::BEER.id(), 3), Item::new_int_int(ItemId::KARAMJA_RUM.id(), 3), Item::new_int_int(ItemId::WINE.id(), 1)])));
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::ZAMBO.id();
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
            Functions::npcsay(player, n, &arr!([s("Hey are you wanting to try some of my fine wines and spirits?"), s("All brewed locally on Karamja island")])).await;
            let option: i32 = Functions::multi_3(player, n, &arr!([s("Yes please"), s("No thankyou")])).await;
            if option == 0 {
                player.set_accessing_shop(&self.f().shop.get());
                ActionSender::show_shop(player, &self.f().shop.get());
            }
        })
    }
}
