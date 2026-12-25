// Translated from com.openrsc.server.plugins.authentic.npcs.ardougne.east.Zenesha by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Zenesha(ZeneshaFields): AbstractShop, "com.openrsc.server.plugins.authentic.npcs.ardougne.east.Zenesha" [] {
        shop: Shop,
    }
    methods {
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| Zenesha::of(this).on_talk_npc(player, n);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| Zenesha::of(this).block_talk_npc(player, n);
        ABSTRACT_SHOP_GET_SHOPS: fn(&Obj, &World) -> Array<Shop> = |this, world| Zenesha::of(this).get_shops(world);
        ABSTRACT_SHOP_IS_MEMBERS: fn(&Obj) -> bool = |this| Zenesha::of(this).is_members();
        ABSTRACT_SHOP_GET_SHOP: fn(&Obj) -> Shop = |this| Zenesha::of(this).get_shop();
    }
}

impl Zenesha {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractShop::init(self);
        self.f().shop.set(Shop::new_6(false, 30000, 100, 60, 2, &arr!([Item::new_int_int(ItemId::BRONZE_PLATE_MAIL_TOP.id(), 3), Item::new_int_int(ItemId::IRON_PLATE_MAIL_TOP.id(), 1), Item::new_int_int(ItemId::STEEL_PLATE_MAIL_TOP.id(), 1), Item::new_int_int(ItemId::BLACK_PLATE_MAIL_TOP.id(), 1), Item::new_int_int(ItemId::MITHRIL_PLATE_MAIL_TOP.id(), 1)])));
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, n, &arr!([s("hello I sell plate mail tops")])).await;
            let menu: i32 = Functions::multi_4(player, n, false, &arr!([s("I'm not intersted"), s("I may be intersted")])).await;
            if menu == 0 {
                Functions::say_3(player, n, &arr!([s("I'm not interested")])).await;
            } else if menu == 1 {
                Functions::say_3(player, n, &arr!([s("I may be interested")])).await;
                Functions::npcsay(player, n, &arr!([s("Look at these fine samples then")])).await;
                player.set_accessing_shop(&self.f().shop.get());
                ActionSender::show_shop(player, &self.f().shop.get());
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::ZENESHA.id();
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
