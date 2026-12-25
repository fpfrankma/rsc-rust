// Translated from com.openrsc.server.plugins.authentic.npcs.hemenster.FishingGuildShop by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub FishingGuildShop(FishingGuildShopFields): AbstractShop, "com.openrsc.server.plugins.authentic.npcs.hemenster.FishingGuildShop" [] {
        shop: Shop,
    }
    methods {
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| FishingGuildShop::of(this).block_talk_npc(player, n);
        ABSTRACT_SHOP_GET_SHOPS: fn(&Obj, &World) -> Array<Shop> = |this, world| FishingGuildShop::of(this).get_shops(world);
        ABSTRACT_SHOP_IS_MEMBERS: fn(&Obj) -> bool = |this| FishingGuildShop::of(this).is_members();
        ABSTRACT_SHOP_GET_SHOP: fn(&Obj) -> Shop = |this| FishingGuildShop::of(this).get_shop();
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| FishingGuildShop::of(this).on_talk_npc(player, n);
    }
}

impl FishingGuildShop {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractShop::init(self);
        self.f().shop.set(Shop::new_6(false, 15000, 100, 70, 2, &arr!([Item::new_int_int(ItemId::FISHING_BAIT.id(), 200), Item::new_int_int(ItemId::FEATHER.id(), 200), Item::new_int_int(ItemId::RAW_COD.id(), 0), Item::new_int_int(ItemId::RAW_MACKEREL.id(), 0), Item::new_int_int(ItemId::RAW_BASS.id(), 0), Item::new_int_int(ItemId::RAW_TUNA.id(), 0), Item::new_int_int(ItemId::RAW_LOBSTER.id(), 0), Item::new_int_int(ItemId::RAW_SWORDFISH.id(), 0), Item::new_int_int(ItemId::COD.id(), 0), Item::new_int_int(ItemId::MACKEREL.id(), 0), Item::new_int_int(ItemId::BASS.id(), 0), Item::new_int_int(ItemId::TUNA.id(), 0), Item::new_int_int(ItemId::LOBSTER.id(), 0)])));
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::SHOPKEEPER_FISHING_GUILD.id();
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
            Functions::npcsay(player, n, &arr!([s("Would you like to buy some fishing equipment"), s("Or sell some fish")])).await;
            let option: i32 = Functions::multi_3(player, n, &arr!([s("Yes please"), s("No thankyou")])).await;
            if option == 0 {
                player.set_accessing_shop(&self.f().shop.get());
                ActionSender::show_shop(player, &self.f().shop.get());
            }
        })
    }
}
