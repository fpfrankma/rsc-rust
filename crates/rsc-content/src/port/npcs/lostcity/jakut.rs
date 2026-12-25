// Translated from com.openrsc.server.plugins.authentic.npcs.lostcity.Jakut by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Jakut(JakutFields): AbstractShop, "com.openrsc.server.plugins.authentic.npcs.lostcity.Jakut" [] {
        shop: Shop,
    }
    methods {
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| Jakut::of(this).on_talk_npc(player, n);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| Jakut::of(this).block_talk_npc(player, n);
        ABSTRACT_SHOP_GET_SHOPS: fn(&Obj, &World) -> Array<Shop> = |this, world| Jakut::of(this).get_shops(world);
        ABSTRACT_SHOP_IS_MEMBERS: fn(&Obj) -> bool = |this| Jakut::of(this).is_members();
        ABSTRACT_SHOP_GET_SHOP: fn(&Obj) -> Shop = |this| Jakut::of(this).get_shop();
    }
}

impl Jakut {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractShop::init(self);
        self.f().shop.set(Shop::new_6(false, 3000, 100, 60, 2, &arr!([Item::new_int_int(ItemId::DRAGON_SWORD.id(), 2)])));
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, n, &arr!([s("Dragon swords, get your Dragon swords"), s("Straight from the plane of frenaskrae")])).await;
            let option: i32 = Functions::multi_4(player, n, false, &arr!([s("Yes please"), s("No thankyou, I'm just browsing the marketplace")])).await;
            match option {
                0 => {
                    Functions::say_3(player, n, &arr!([s("Yes Please")])).await;
                    player.set_accessing_shop(&self.f().shop.get());
                    ActionSender::show_shop(player, &self.f().shop.get());
                }
                1 => {
                    Functions::say_3(player, n, &arr!([s("No thankyou, I'm just browsing the marketplace")])).await;
                }
                _ => {}
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::JAKUT.id();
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
