// Translated from com.openrsc.server.plugins.authentic.npcs.falador.FlynnMaces by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub FlynnMaces(FlynnMacesFields): AbstractShop, "com.openrsc.server.plugins.authentic.npcs.falador.FlynnMaces" [] {
        shop: Shop,
    }
    methods {
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| FlynnMaces::of(this).block_talk_npc(player, n);
        ABSTRACT_SHOP_GET_SHOPS: fn(&Obj, &World) -> Array<Shop> = |this, world| FlynnMaces::of(this).get_shops(world);
        ABSTRACT_SHOP_IS_MEMBERS: fn(&Obj) -> bool = |this| FlynnMaces::of(this).is_members();
        ABSTRACT_SHOP_GET_SHOP: fn(&Obj) -> Shop = |this| FlynnMaces::of(this).get_shop();
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| FlynnMaces::of(this).on_talk_npc(player, n);
    }
}

impl FlynnMaces {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractShop::init(self);
        self.f().shop.set(Shop::new_6(false, 25000, 100, 60, 1, &arr!([Item::new_int_int(ItemId::BRONZE_MACE.id(), 5), Item::new_int_int(ItemId::IRON_MACE.id(), 4), Item::new_int_int(ItemId::STEEL_MACE.id(), 4), Item::new_int_int(ItemId::MITHRIL_MACE.id(), 3), Item::new_int_int(ItemId::ADAMANTITE_MACE.id(), 2)])));
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::FLYNN.id();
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
            Functions::npcsay(player, n, &arr!([s("Hello do you want to buy or sell any maces?")])).await;
            let opt: i32 = Functions::multi_4(player, n, false, &arr!([s("No thanks"), s("Well I'll have a look anyway")])).await;
            if opt == 0 {
                Functions::say_3(player, n, &arr!([s("no thanks")])).await;
            } else if opt == 1 {
                Functions::say_3(player, n, &arr!([s("Well I'll have a look anyway")])).await;
                player.set_accessing_shop(&self.f().shop.get());
                ActionSender::show_shop(player, &self.f().shop.get());
            }
        })
    }
}
