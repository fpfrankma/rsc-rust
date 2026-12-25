// Translated from com.openrsc.server.plugins.authentic.npcs.gutanoth.OgreTrader by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub OgreTrader(OgreTraderFields): AbstractShop, "com.openrsc.server.plugins.authentic.npcs.gutanoth.OgreTrader" [] {
        shop: Shop,
    }
    methods {
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| OgreTrader::of(this).block_talk_npc(player, n);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| OgreTrader::of(this).on_talk_npc(player, n);
        ABSTRACT_SHOP_GET_SHOPS: fn(&Obj, &World) -> Array<Shop> = |this, world| OgreTrader::of(this).get_shops(world);
        ABSTRACT_SHOP_IS_MEMBERS: fn(&Obj) -> bool = |this| OgreTrader::of(this).is_members();
        ABSTRACT_SHOP_GET_SHOP: fn(&Obj) -> Shop = |this| OgreTrader::of(this).get_shop();
    }
}

impl OgreTrader {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractShop::init(self);
        self.f().shop.set(Shop::new_6(false, 15000, 130, 40, 3, &arr!([Item::new_int_int(ItemId::POT.id(), 3), Item::new_int_int(ItemId::JUG.id(), 2), Item::new_int_int(ItemId::KNIFE.id(), 2), Item::new_int_int(ItemId::BUCKET.id(), 2), Item::new_int_int(ItemId::TINDERBOX.id(), 2), Item::new_int_int(ItemId::CHISEL.id(), 2), Item::new_int_int(ItemId::HAMMER.id(), 5), Item::new_int_int(ItemId::SLEEPING_BAG.id(), 10)])));
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::OGRE_TRADER_GENSTORE.id();
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, n, &arr!([s("What the human be wantin'")])).await;
            let menu: i32 = Functions::multi_3(player, n, &arr!([s("Can I see what you are selling ?"), s("I don't need anything")])).await;
            if menu == 0 {
                Functions::npcsay(player, n, &arr!([s("I suppose so...")])).await;
                player.set_accessing_shop(&self.f().shop.get());
                ActionSender::show_shop(player, &self.f().shop.get());
            } else if menu == 1 {
                Functions::npcsay(player, n, &arr!([s("As you wish")])).await;
            }
        })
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
