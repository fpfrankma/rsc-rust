// Translated from com.openrsc.server.plugins.authentic.npcs.grandtree.HudoGlenfadGroceries by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub HudoGlenfadGroceries(HudoGlenfadGroceriesFields): AbstractShop, "com.openrsc.server.plugins.authentic.npcs.grandtree.HudoGlenfadGroceries" [] {
        shop: Shop,
    }
    methods {
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| HudoGlenfadGroceries::of(this).on_talk_npc(player, n);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| HudoGlenfadGroceries::of(this).block_talk_npc(player, n);
        ABSTRACT_SHOP_GET_SHOPS: fn(&Obj, &World) -> Array<Shop> = |this, world| HudoGlenfadGroceries::of(this).get_shops(world);
        ABSTRACT_SHOP_IS_MEMBERS: fn(&Obj) -> bool = |this| HudoGlenfadGroceries::of(this).is_members();
        ABSTRACT_SHOP_GET_SHOP: fn(&Obj) -> Shop = |this| HudoGlenfadGroceries::of(this).get_shop();
    }
}

impl HudoGlenfadGroceries {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractShop::init(self);
        self.f().shop.set(Shop::new_6(false, 30000, 100, 55, 1, &arr!([Item::new_int_int(ItemId::GIANNE_DOUGH.id(), 8), Item::new_int_int(ItemId::EQUA_LEAVES.id(), 5), Item::new_int_int(ItemId::POT_OF_FLOUR.id(), 5), Item::new_int_int(ItemId::GNOME_SPICE.id(), 5), Item::new_int_int(ItemId::ONION.id(), 5), Item::new_int_int(ItemId::POTATO.id(), 3), Item::new_int_int(ItemId::CABBAGE.id(), 3), Item::new_int_int(ItemId::TOMATO.id(), 5), Item::new_int_int(ItemId::CHEESE.id(), 5), Item::new_int_int(ItemId::LIME.id(), 5), Item::new_int_int(ItemId::ORANGE.id(), 5), Item::new_int_int(ItemId::LEMON.id(), 5), Item::new_int_int(ItemId::FRESH_PINEAPPLE.id(), 5), Item::new_int_int(ItemId::DWELLBERRIES.id(), 3), Item::new_int_int(ItemId::COCKTAIL_SHAKER.id(), 5), Item::new_int_int(ItemId::CHOCOLATE_BAR.id(), 8), Item::new_int_int(ItemId::CHOCOLATE_DUST.id(), 5), Item::new_int_int(ItemId::CREAM.id(), 5), Item::new_int_int(ItemId::MILK.id(), 5), Item::new_int_int(ItemId::KNIFE.id(), 5), Item::new_int_int(ItemId::GIANNE_COOK_BOOK.id(), 5)])));
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::say_3(player, n, &arr!([s("hello there")])).await;
            Functions::npcsay(player, n, &arr!([s("good day ..and a beautiful one at that"), s("would you like some groceries? i have a large selection")])).await;
            let option: i32 = Functions::multi_3(player, n, &arr!([s("no thankyou"), s("i'll have a look")])).await;
            match option {
                0 => {
                    Functions::npcsay(player, n, &arr!([s("ahh well, all the best to you")])).await;
                }
                1 => {
                    Functions::npcsay(player, n, &arr!([s("great stuff")])).await;
                    player.set_accessing_shop(&self.f().shop.get());
                    ActionSender::show_shop(player, &self.f().shop.get());
                }
                _ => {}
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::HUDO_GLENFAD.id();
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
