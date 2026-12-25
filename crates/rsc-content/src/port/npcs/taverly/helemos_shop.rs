// Translated from com.openrsc.server.plugins.authentic.npcs.taverly.HelemosShop by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub HelemosShop(HelemosShopFields): AbstractShop, "com.openrsc.server.plugins.authentic.npcs.taverly.HelemosShop" [] {
        shop: Shop,
    }
    methods {
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| HelemosShop::of(this).block_talk_npc(player, n);
        ABSTRACT_SHOP_GET_SHOPS: fn(&Obj, &World) -> Array<Shop> = |this, world| HelemosShop::of(this).get_shops(world);
        ABSTRACT_SHOP_IS_MEMBERS: fn(&Obj) -> bool = |this| HelemosShop::of(this).is_members();
        ABSTRACT_SHOP_GET_SHOP: fn(&Obj) -> Shop = |this| HelemosShop::of(this).get_shop();
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| HelemosShop::of(this).on_talk_npc(player, n);
    }
}

impl HelemosShop {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractShop::init(self);
        self.f().shop.set(Shop::new_6(false, 60000, 100, 55, 3, &arr!([Item::new_int_int(ItemId::DRAGON_AXE.id(), 1)])));
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::HELEMOS.id();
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
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, n, &arr!([s("Welcome to the hero's guild")])).await;
            let option: i32 = Functions::multi_4(player, n, false, &arr!([s("So do you sell anything here?"), s("So what can I do here?")])).await;
            if option == 0 {
                Functions::say_3(player, n, &arr!([s("So do you sell anything here?")])).await;
                Functions::npcsay(player, n, &arr!([s("Why yes we do run an exclusive shop for our members")])).await;
                player.set_accessing_shop(&self.f().shop.get());
                ActionSender::show_shop(player, &self.f().shop.get());
            } else if option == 1 {
                Functions::say_3(player, n, &arr!([s("so what can I do here?")])).await;
                Functions::npcsay(player, n, &arr!([s("Look around there are all sorts of things to keep our members entertained")])).await;
            }
        })
    }
}
