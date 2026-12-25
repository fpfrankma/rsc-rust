// Translated from com.openrsc.server.plugins.authentic.npcs.barbarian.PeksaHelmets by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub PeksaHelmets(PeksaHelmetsFields): AbstractShop, "com.openrsc.server.plugins.authentic.npcs.barbarian.PeksaHelmets" [] {
        shop: Shop,
    }
    methods {
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| PeksaHelmets::of(this).block_talk_npc(player, n);
        ABSTRACT_SHOP_GET_SHOPS: fn(&Obj, &World) -> Array<Shop> = |this, world| PeksaHelmets::of(this).get_shops(world);
        ABSTRACT_SHOP_IS_MEMBERS: fn(&Obj) -> bool = |this| PeksaHelmets::of(this).is_members();
        ABSTRACT_SHOP_GET_SHOP: fn(&Obj) -> Shop = |this| PeksaHelmets::of(this).get_shop();
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| PeksaHelmets::of(this).on_talk_npc(player, n);
    }
}

impl PeksaHelmets {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractShop::init(self);
        self.f().shop.set(Shop::new_6(false, 25000, 100, 60, 1, &arr!([Item::new_int_int(ItemId::MEDIUM_BRONZE_HELMET.id(), 5), Item::new_int_int(ItemId::MEDIUM_IRON_HELMET.id(), 3), Item::new_int_int(ItemId::MEDIUM_STEEL_HELMET.id(), 3), Item::new_int_int(ItemId::MEDIUM_MITHRIL_HELMET.id(), 1), Item::new_int_int(ItemId::MEDIUM_ADAMANTITE_HELMET.id(), 1), Item::new_int_int(ItemId::LARGE_BRONZE_HELMET.id(), 4), Item::new_int_int(ItemId::LARGE_IRON_HELMET.id(), 3), Item::new_int_int(ItemId::LARGE_STEEL_HELMET.id(), 2), Item::new_int_int(ItemId::LARGE_MITHRIL_HELMET.id(), 1), Item::new_int_int(ItemId::LARGE_ADAMANTITE_HELMET.id(), 1)])));
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::PEKSA.id();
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
            Functions::npcsay(player, n, &arr!([s("Are you interested in buying or selling a helmet?")])).await;
            let option: i32 = Functions::multi_3(player, n, &arr!([s("I could be, yes"), s("No, I'll pass on that")])).await;
            if option == 0 {
                Functions::npcsay(player, n, &arr!([s("Well look at all these great helmets!")])).await;
                player.set_accessing_shop(&self.f().shop.get());
                ActionSender::show_shop(player, &self.f().shop.get());
            } else if option == 1 {
                Functions::npcsay(player, n, &arr!([s("Well come back if you change your mind")])).await;
            }
        })
    }
}
