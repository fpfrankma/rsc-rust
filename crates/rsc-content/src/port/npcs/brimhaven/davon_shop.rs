// Translated from com.openrsc.server.plugins.authentic.npcs.brimhaven.DavonShop by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub DavonShop(DavonShopFields): AbstractShop, "com.openrsc.server.plugins.authentic.npcs.brimhaven.DavonShop" [] {
        shop: Shop,
    }
    methods {
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| DavonShop::of(this).on_talk_npc(player, n);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| DavonShop::of(this).block_talk_npc(player, n);
        ABSTRACT_SHOP_GET_SHOPS: fn(&Obj, &World) -> Array<Shop> = |this, world| DavonShop::of(this).get_shops(world);
        ABSTRACT_SHOP_IS_MEMBERS: fn(&Obj) -> bool = |this| DavonShop::of(this).is_members();
        ABSTRACT_SHOP_GET_SHOP: fn(&Obj) -> Shop = |this| DavonShop::of(this).get_shop();
    }
}

impl DavonShop {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractShop::init(self);
        self.f().shop.set(Shop::new_6(false, 60000 * 2, 120, 90, 2, &arr!([Item::new_int_int(ItemId::UNSTRUNG_HOLY_SYMBOL_OF_SARADOMIN.id(), 0), Item::new_int_int(ItemId::SAPPHIRE_AMULET_OF_MAGIC.id(), 1), Item::new_int_int(ItemId::EMERALD_AMULET_OF_PROTECTION.id(), 0), Item::new_int_int(ItemId::RUBY_AMULET_OF_STRENGTH.id(), 0), Item::new_int_int(ItemId::DIAMOND_AMULET_OF_POWER.id(), 0)])));
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, n, &arr!([s("Pssst come here if you want to do some amulet trading")])).await;
            let menu: i32 = Functions::multi_3(player, n, &arr!([s("What are you selling?"), s("What do you mean pssst?"), s("Why don't you ever restock some types of amulets?")])).await;
            if menu == 0 {
                player.message(&s("Davon opens up his jacket to reveal some amulets"));
                player.set_accessing_shop(&self.f().shop.get());
                ActionSender::show_shop(player, &self.f().shop.get());
            } else if menu == 1 {
                Functions::npcsay(player, n, &arr!([s("I was clearing my throat")])).await;
            } else if menu == 2 {
                Functions::npcsay(player, n, &arr!([s("Some of these amulets are very hard to get"), s("I have to wait until an adventurer supplies me")])).await;
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::DAVON.id();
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
