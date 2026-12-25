// Translated from com.openrsc.server.plugins.authentic.npcs.varrock.HorvikTheArmourer by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub HorvikTheArmourer(HorvikTheArmourerFields): AbstractShop, "com.openrsc.server.plugins.authentic.npcs.varrock.HorvikTheArmourer" [] {
        shop: Shop,
    }
    methods {
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| HorvikTheArmourer::of(this).block_talk_npc(player, n);
        ABSTRACT_SHOP_GET_SHOPS: fn(&Obj, &World) -> Array<Shop> = |this, world| HorvikTheArmourer::of(this).get_shops(world);
        ABSTRACT_SHOP_IS_MEMBERS: fn(&Obj) -> bool = |this| HorvikTheArmourer::of(this).is_members();
        ABSTRACT_SHOP_GET_SHOP: fn(&Obj) -> Shop = |this| HorvikTheArmourer::of(this).get_shop();
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| HorvikTheArmourer::of(this).on_talk_npc(player, n);
    }
}

impl HorvikTheArmourer {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractShop::init(self);
        self.f().shop.set(Shop::new_6(false, 30000, 100, 60, 2, &arr!([Item::new_int_int(ItemId::BRONZE_CHAIN_MAIL_BODY.id(), 5), Item::new_int_int(ItemId::IRON_CHAIN_MAIL_BODY.id(), 3), Item::new_int_int(ItemId::STEEL_CHAIN_MAIL_BODY.id(), 3), Item::new_int_int(ItemId::MITHRIL_CHAIN_MAIL_BODY.id(), 1), Item::new_int_int(ItemId::BRONZE_PLATE_MAIL_BODY.id(), 3), Item::new_int_int(ItemId::IRON_PLATE_MAIL_BODY.id(), 1), Item::new_int_int(ItemId::STEEL_PLATE_MAIL_BODY.id(), 1), Item::new_int_int(ItemId::BLACK_PLATE_MAIL_BODY.id(), 1), Item::new_int_int(ItemId::MITHRIL_PLATE_MAIL_BODY.id(), 1), Item::new_int_int(ItemId::IRON_PLATE_MAIL_LEGS.id(), 1)])));
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::HORVIK_THE_ARMOURER.id();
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
            Functions::npcsay(player, n, &arr!([s("Hello, do you need any help?")])).await;
            let option: i32 = Functions::multi_3(player, n, &arr!([s("No thanks. I'm just looking around"), s("Do you want to trade?")])).await;
            if option == 1 {
                Functions::npcsay(player, n, &arr!([s("Yes, I have a fine selection of armour")])).await;
                player.set_accessing_shop(&self.f().shop.get());
                ActionSender::show_shop(player, &self.f().shop.get());
            }
        })
    }
}
