// Translated from com.openrsc.server.plugins.authentic.npcs.shilo.Fernahei by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Fernahei(FernaheiFields): AbstractShop, "com.openrsc.server.plugins.authentic.npcs.shilo.Fernahei" [] {
        shop: Shop,
    }
    methods {
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| Fernahei::of(this).on_talk_npc(player, n);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| Fernahei::of(this).block_talk_npc(player, n);
        ABSTRACT_SHOP_GET_SHOPS: fn(&Obj, &World) -> Array<Shop> = |this, world| Fernahei::of(this).get_shops(world);
        ABSTRACT_SHOP_IS_MEMBERS: fn(&Obj) -> bool = |this| Fernahei::of(this).is_members();
        ABSTRACT_SHOP_GET_SHOP: fn(&Obj) -> Shop = |this| Fernahei::of(this).get_shop();
    }
}

impl Fernahei {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractShop::init(self);
        self.f().shop.set(Shop::new_6(false, 15000, 100, 70, 2, &arr!([Item::new_int_int(ItemId::FISHING_ROD.id(), 5), Item::new_int_int(ItemId::FLY_FISHING_ROD.id(), 5), Item::new_int_int(ItemId::FISHING_BAIT.id(), 200), Item::new_int_int(ItemId::FEATHER.id(), 200), Item::new_int_int(ItemId::RAW_TROUT.id(), 0), Item::new_int_int(ItemId::RAW_PIKE.id(), 0), Item::new_int_int(ItemId::RAW_SALMON.id(), 0)])));
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::FERNAHEI.id() {
                Functions::npcsay(player, n, &arr!([s("Welcome to Fernahei's Fishing Shop Bwana!"), s("Would you like to see my items?")])).await;
                let menu: i32 = Functions::multi_3(player, n, &arr!([s("Yes please!"), s("No, but thanks for the offer.")])).await;
                if menu == 0 {
                    player.set_accessing_shop(&self.f().shop.get());
                    ActionSender::show_shop(player, &self.f().shop.get());
                } else if menu == 1 {
                    Functions::npcsay(player, n, &arr!([s("That's fine and thanks for your interest.")])).await;
                }
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::FERNAHEI.id();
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
