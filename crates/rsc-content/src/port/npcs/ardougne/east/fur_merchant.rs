// Translated from com.openrsc.server.plugins.authentic.npcs.ardougne.east.FurMerchant by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub FurMerchant(FurMerchantFields): AbstractShop, "com.openrsc.server.plugins.authentic.npcs.ardougne.east.FurMerchant" [] {
        shop: Shop,
    }
    methods {
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| FurMerchant::of(this).on_talk_npc(player, n);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| FurMerchant::of(this).block_talk_npc(player, n);
        ABSTRACT_SHOP_GET_SHOPS: fn(&Obj, &World) -> Array<Shop> = |this, world| FurMerchant::of(this).get_shops(world);
        ABSTRACT_SHOP_IS_MEMBERS: fn(&Obj) -> bool = |this| FurMerchant::of(this).is_members();
        ABSTRACT_SHOP_GET_SHOP: fn(&Obj) -> Shop = |this| FurMerchant::of(this).get_shop();
    }
}

impl FurMerchant {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractShop::init(self);
        self.f().shop.set(Shop::new_6(false, 15000, 120, 95, 2, &arr!([Item::new_int_int(ItemId::FUR.id(), 3), Item::new_int_int(ItemId::GREY_WOLF_FUR.id(), 3)])));
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if player.get_cache().has_key(&s("furStolen")) && Instant::now().get_epoch_second() < player.get_cache().get_long(&s("furStolen")) + 1200 {
                Functions::npcsay(player, n, &arr!([s("Do you really think I'm going to buy something"), s("That you have just stolen from me"), s("guards guards")])).await;
                let mut attacker: Npc = Functions::ifnearvisnpc(player, NpcId::KNIGHT.id(), 5);
                if attacker.is_null() {
                    attacker = Functions::ifnearvisnpc(player, NpcId::GUARD_ARDOUGNE.id(), 5);
                }
                if !attacker.is_null() {
                    attacker.set_chasing(player);
                }
            } else {
                Functions::npcsay(player, n, &arr!([s("would you like to do some fur trading?")])).await;
                let menu: i32 = Functions::multi_4(player, n, false, &arr!([s("yes please"), s("No thank you")])).await;
                if menu == 0 {
                    Functions::say_3(player, n, &arr!([s("Yes please")])).await;
                    player.set_accessing_shop(&self.f().shop.get());
                    ActionSender::show_shop(player, &self.f().shop.get());
                } else if menu == 1 {
                    Functions::say_3(player, n, &arr!([s("No thank you")])).await;
                }
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::FUR_TRADER.id();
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
