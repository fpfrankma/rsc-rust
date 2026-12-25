// Translated from com.openrsc.server.plugins.authentic.npcs.ardougne.east.SilverMerchant by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub SilverMerchant(SilverMerchantFields): AbstractShop, "com.openrsc.server.plugins.authentic.npcs.ardougne.east.SilverMerchant" [] {
        shop: Shop,
    }
    methods {
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| SilverMerchant::of(this).on_talk_npc(player, n);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| SilverMerchant::of(this).block_talk_npc(player, n);
        ABSTRACT_SHOP_GET_SHOPS: fn(&Obj, &World) -> Array<Shop> = |this, world| SilverMerchant::of(this).get_shops(world);
        ABSTRACT_SHOP_IS_MEMBERS: fn(&Obj) -> bool = |this| SilverMerchant::of(this).is_members();
        ABSTRACT_SHOP_GET_SHOP: fn(&Obj) -> Shop = |this| SilverMerchant::of(this).get_shop();
    }
}

impl SilverMerchant {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractShop::init(self);
        self.f().shop.set(Shop::new_6(false, 60000 * 2, 100, 70, 2, &arr!([Item::new_int_int(ItemId::UNSTRUNG_HOLY_SYMBOL_OF_SARADOMIN.id(), 2), Item::new_int_int(ItemId::SILVER.id(), 1), Item::new_int_int(ItemId::SILVER_BAR.id(), 1)])));
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if player.get_cache().has_key(&s("silverStolen")) && Instant::now().get_epoch_second() < player.get_cache().get_long(&s("silverStolen")) + 1200 {
                Functions::npcsay(player, n, &arr!([s("Do you really think I'm going to buy something"), s("That you have just stolen from me"), s("guards guards")])).await;
                let mut attacker: Npc = Functions::ifnearvisnpc(player, NpcId::PALADIN.id(), 5);
                if attacker.is_null() {
                    attacker = Functions::ifnearvisnpc(player, NpcId::KNIGHT.id(), 5);
                }
                if attacker.is_null() {
                    attacker = Functions::ifnearvisnpc(player, NpcId::GUARD_ARDOUGNE.id(), 5);
                }
                if !attacker.is_null() {
                    attacker.set_chasing(player);
                }
            } else {
                Functions::npcsay(player, n, &arr!([s("Silver! Silver!"), s("Best prices for buying and selling in all Kandarin!")])).await;
                let menu: i32 = Functions::multi_3(player, n, &arr!([s("Yes please"), s("No thankyou")])).await;
                if menu == 0 {
                    player.set_accessing_shop(&self.f().shop.get());
                    ActionSender::show_shop(player, &self.f().shop.get());
                }
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::SILVER_MERCHANT.id();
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
