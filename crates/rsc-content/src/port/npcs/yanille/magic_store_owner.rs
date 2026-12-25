// Translated from com.openrsc.server.plugins.authentic.npcs.yanille.MagicStoreOwner by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub MagicStoreOwner(MagicStoreOwnerFields): AbstractShop, "com.openrsc.server.plugins.authentic.npcs.yanille.MagicStoreOwner" [] {
        shop: Shop,
    }
    methods {
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| MagicStoreOwner::of(this).on_talk_npc(player, n);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| MagicStoreOwner::of(this).block_talk_npc(player, n);
        ABSTRACT_SHOP_GET_SHOPS: fn(&Obj, &World) -> Array<Shop> = |this, world| MagicStoreOwner::of(this).get_shops(world);
        ABSTRACT_SHOP_IS_MEMBERS: fn(&Obj) -> bool = |this| MagicStoreOwner::of(this).is_members();
        ABSTRACT_SHOP_GET_SHOP: fn(&Obj) -> Shop = |this| MagicStoreOwner::of(this).get_shop();
    }
}

impl MagicStoreOwner {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractShop::init(self);
        self.f().shop.set(Shop::new_6(false, 3000, 100, 75, 2, &arr!([Item::new_int_int(ItemId::FIRE_RUNE.id(), 50), Item::new_int_int(ItemId::WATER_RUNE.id(), 50), Item::new_int_int(ItemId::AIR_RUNE.id(), 50), Item::new_int_int(ItemId::EARTH_RUNE.id(), 50), Item::new_int_int(ItemId::MIND_RUNE.id(), 50), Item::new_int_int(ItemId::BODY_RUNE.id(), 50), Item::new_int_int(ItemId::SOUL_RUNE.id(), 30), Item::new_int_int(ItemId::BATTLESTAFF.id(), 5), Item::new_int_int(ItemId::STAFF_OF_AIR.id(), 2), Item::new_int_int(ItemId::STAFF_OF_WATER.id(), 2), Item::new_int_int(ItemId::STAFF_OF_EARTH.id(), 2), Item::new_int_int(ItemId::STAFF_OF_FIRE.id(), 2)])));
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, n, &arr!([s("Welcome to the magic guild store"), s("would you like to buy some magic supplies?")])).await;
            let option: i32 = Functions::multi_3(player, n, &arr!([s("Yes please"), s("No thankyou")])).await;
            match option {
                0 => {
                    player.set_accessing_shop(&self.f().shop.get());
                    ActionSender::show_shop(player, &self.f().shop.get());
                }
                _ => {}
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::MAGIC_STORE_OWNER.id();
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
