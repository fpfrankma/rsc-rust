// Translated from com.openrsc.server.plugins.authentic.npcs.gutanoth.GrudsHerblawStall by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub GrudsHerblawStall(GrudsHerblawStallFields): AbstractShop, "com.openrsc.server.plugins.authentic.npcs.gutanoth.GrudsHerblawStall" [] {
        shop: Shop,
    }
    methods {
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| GrudsHerblawStall::of(this).on_talk_npc(player, n);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| GrudsHerblawStall::of(this).block_talk_npc(player, n);
        ABSTRACT_SHOP_GET_SHOPS: fn(&Obj, &World) -> Array<Shop> = |this, world| GrudsHerblawStall::of(this).get_shops(world);
        ABSTRACT_SHOP_IS_MEMBERS: fn(&Obj) -> bool = |this| GrudsHerblawStall::of(this).is_members();
        ABSTRACT_SHOP_GET_SHOP: fn(&Obj) -> Shop = |this| GrudsHerblawStall::of(this).get_shop();
    }
}

impl GrudsHerblawStall {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractShop::init(self);
        self.f().shop.set(Shop::new_6(false, 3000, 100, 70, 2, &arr!([Item::new_int_int(ItemId::EMPTY_VIAL.id(), 50), Item::new_int_int(ItemId::PESTLE_AND_MORTAR.id(), 3), Item::new_int_int(ItemId::EYE_OF_NEWT.id(), 50)])));
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, n, &arr!([s("Does The little creature want to buy sumfin'")])).await;
            let menu: i32 = Functions::multi_3(player, n, &arr!([s("Yes I do"), s("No I don't")])).await;
            if menu == 0 {
                Functions::npcsay(player, n, &arr!([s("Welcome to Grud's herblaw stall")])).await;
                player.set_accessing_shop(&self.f().shop.get());
                ActionSender::show_shop(player, &self.f().shop.get());
            } else if menu == 1 {
                Functions::npcsay(player, n, &arr!([s("Suit yourself")])).await;
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::OGRE_MERCHANT.id();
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
