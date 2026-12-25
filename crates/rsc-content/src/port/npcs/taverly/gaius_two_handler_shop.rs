// Translated from com.openrsc.server.plugins.authentic.npcs.taverly.GaiusTwoHandlerShop by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub GaiusTwoHandlerShop(GaiusTwoHandlerShopFields): AbstractShop, "com.openrsc.server.plugins.authentic.npcs.taverly.GaiusTwoHandlerShop" [] {
        shop: Shop,
    }
    methods {
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| GaiusTwoHandlerShop::of(this).block_talk_npc(player, n);
        ABSTRACT_SHOP_GET_SHOPS: fn(&Obj, &World) -> Array<Shop> = |this, world| GaiusTwoHandlerShop::of(this).get_shops(world);
        ABSTRACT_SHOP_IS_MEMBERS: fn(&Obj) -> bool = |this| GaiusTwoHandlerShop::of(this).is_members();
        ABSTRACT_SHOP_GET_SHOP: fn(&Obj) -> Shop = |this| GaiusTwoHandlerShop::of(this).get_shop();
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| GaiusTwoHandlerShop::of(this).on_talk_npc(player, n);
    }
}

impl GaiusTwoHandlerShop {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractShop::init(self);
        self.f().shop.set(Shop::new_6(false, 30000, 100, 60, 2, &arr!([Item::new_int_int(ItemId::BRONZE_2_HANDED_SWORD.id(), 4), Item::new_int_int(ItemId::IRON_2_HANDED_SWORD.id(), 3), Item::new_int_int(ItemId::STEEL_2_HANDED_SWORD.id(), 2), Item::new_int_int(ItemId::BLACK_2_HANDED_SWORD.id(), 1), Item::new_int_int(ItemId::MITHRIL_2_HANDED_SWORD.id(), 1), Item::new_int_int(ItemId::ADAMANTITE_2_HANDED_SWORD.id(), 1)])));
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::GAIUS.id();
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
            Functions::npcsay(player, n, &arr!([s("Welcome to my two handed sword shop")])).await;
            let option: i32 = Functions::multi_4(player, n, false, &arr!([s("Let's trade"), s("thankyou")])).await;
            if option == 0 {
                Functions::say_3(player, n, &arr!([s("Let's trade")])).await;
                player.set_accessing_shop(&self.f().shop.get());
                ActionSender::show_shop(player, &self.f().shop.get());
            } else if option == 1 {
                Functions::say_3(player, n, &arr!([s("Thankyou")])).await;
            }
        })
    }
}
