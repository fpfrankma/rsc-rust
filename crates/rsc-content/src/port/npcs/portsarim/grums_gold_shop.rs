// Translated from com.openrsc.server.plugins.authentic.npcs.portsarim.GrumsGoldShop by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub GrumsGoldShop(GrumsGoldShopFields): AbstractShop, "com.openrsc.server.plugins.authentic.npcs.portsarim.GrumsGoldShop" [] {
        shop: Shop,
    }
    methods {
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| GrumsGoldShop::of(this).block_talk_npc(player, n);
        ABSTRACT_SHOP_GET_SHOPS: fn(&Obj, &World) -> Array<Shop> = |this, world| GrumsGoldShop::of(this).get_shops(world);
        ABSTRACT_SHOP_IS_MEMBERS: fn(&Obj) -> bool = |this| GrumsGoldShop::of(this).is_members();
        ABSTRACT_SHOP_GET_SHOP: fn(&Obj) -> Shop = |this| GrumsGoldShop::of(this).get_shop();
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| GrumsGoldShop::of(this).on_talk_npc(player, n);
    }
}

impl GrumsGoldShop {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractShop::init(self);
        self.f().shop.set(Shop::new_6(false, 30000, 100, 70, 2, &arr!([Item::new_int_int(ItemId::GOLD_RING.id(), 0), Item::new_int_int(ItemId::SAPPHIRE_RING.id(), 0), Item::new_int_int(ItemId::EMERALD_RING.id(), 0), Item::new_int_int(ItemId::RUBY_RING.id(), 0), Item::new_int_int(ItemId::DIAMOND_RING.id(), 0), Item::new_int_int(ItemId::GOLD_NECKLACE.id(), 0), Item::new_int_int(ItemId::SAPPHIRE_NECKLACE.id(), 0), Item::new_int_int(ItemId::EMERALD_NECKLACE.id(), 0), Item::new_int_int(ItemId::RUBY_NECKLACE.id(), 0), Item::new_int_int(ItemId::DIAMOND_NECKLACE.id(), 0), Item::new_int_int(ItemId::GOLD_AMULET.id(), 0), Item::new_int_int(ItemId::SAPPHIRE_AMULET.id(), 0)])));
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::GRUM.id();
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
            Functions::npcsay(player, n, &arr!([s("Would you like to buy or sell some gold jewellery?")])).await;
            let option: i32 = Functions::multi_4(player, n, false, &arr!([s("Yes please"), s("No, I'm not that rich")])).await;
            match option {
                0 => {
                    Functions::say_3(player, n, &arr!([s("Yes Please")])).await;
                    player.set_accessing_shop(&self.f().shop.get());
                    ActionSender::show_shop(player, &self.f().shop.get());
                }
                1 => {
                    Functions::say_3(player, n, &arr!([s("No, I'm not that rich")])).await;
                    Functions::npcsay(player, n, &arr!([s("Get out then we don't want any riff-raff in here")])).await;
                }
                _ => {}
            }
        })
    }
}
