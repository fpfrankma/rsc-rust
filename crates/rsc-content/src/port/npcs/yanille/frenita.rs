// Translated from com.openrsc.server.plugins.authentic.npcs.yanille.Frenita by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Frenita(FrenitaFields): AbstractShop, "com.openrsc.server.plugins.authentic.npcs.yanille.Frenita" [] {
        shop: Shop,
    }
    methods {
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| Frenita::of(this).on_talk_npc(player, n);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| Frenita::of(this).block_talk_npc(player, n);
        ABSTRACT_SHOP_GET_SHOPS: fn(&Obj, &World) -> Array<Shop> = |this, world| Frenita::of(this).get_shops(world);
        ABSTRACT_SHOP_IS_MEMBERS: fn(&Obj) -> bool = |this| Frenita::of(this).is_members();
        ABSTRACT_SHOP_GET_SHOP: fn(&Obj) -> Shop = |this| Frenita::of(this).get_shop();
    }
}

impl Frenita {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractShop::init(self);
        self.f().shop.set(Shop::new_6(false, 3000, 100, 55, 1, &arr!([Item::new_int_int(ItemId::PIE_DISH.id(), 5), Item::new_int_int(ItemId::COOKING_APPLE.id(), 2), Item::new_int_int(ItemId::CAKE_TIN.id(), 2), Item::new_int_int(ItemId::BOWL.id(), 2), Item::new_int_int(ItemId::POTATO.id(), 5), Item::new_int_int(ItemId::TINDERBOX.id(), 4), Item::new_int_int(ItemId::JUG.id(), 1), Item::new_int_int(ItemId::POT.id(), 8), Item::new_int_int(ItemId::CHOCOLATE_BAR.id(), 2), Item::new_int_int(ItemId::POT_OF_FLOUR.id(), 8)])));
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, n, &arr!([s("Would you like to buy some cooking equipment")])).await;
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
        return n.get_id() == NpcId::FRENITA.id();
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
