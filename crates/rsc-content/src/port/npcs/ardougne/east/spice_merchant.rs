// Translated from com.openrsc.server.plugins.authentic.npcs.ardougne.east.SpiceMerchant by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub SpiceMerchant(SpiceMerchantFields): AbstractShop, "com.openrsc.server.plugins.authentic.npcs.ardougne.east.SpiceMerchant" [] {
        shop: Shop,
    }
    methods {
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| SpiceMerchant::of(this).on_talk_npc(player, n);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| SpiceMerchant::of(this).block_talk_npc(player, n);
        ABSTRACT_SHOP_GET_SHOPS: fn(&Obj, &World) -> Array<Shop> = |this, world| SpiceMerchant::of(this).get_shops(world);
        ABSTRACT_SHOP_IS_MEMBERS: fn(&Obj) -> bool = |this| SpiceMerchant::of(this).is_members();
        ABSTRACT_SHOP_GET_SHOP: fn(&Obj) -> Shop = |this| SpiceMerchant::of(this).get_shop();
    }
}

impl SpiceMerchant {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractShop::init(self);
        self.f().shop.set(Shop::new_6(false, 15000, 100, 70, 2, &arr!([Item::new_int_int(ItemId::SPICE.id(), 1)])));
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if player.get_cache().has_key(&s("spiceStolen")) && Instant::now().get_epoch_second() < player.get_cache().get_long(&s("spiceStolen")) + 1200 {
                Functions::npcsay(player, n, &arr!([s("Do you really think I'm going to buy something"), s("That you have just stolen from me"), s("guards guards")])).await;
                let mut attacker: Npc = Functions::ifnearvisnpc(player, NpcId::HERO.id(), 5);
                if attacker.is_null() {
                    attacker = Functions::ifnearvisnpc(player, NpcId::PALADIN.id(), 5);
                }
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
                Functions::npcsay(player, n, &arr!([s("Get your exotic spices here"), s("rare very valuable spices here")])).await;
                let menu: i32 = Functions::multi_4(player, n, false, &arr!([s("Lets have a look them then"), s("No thank you I'm not interested")])).await;
                if menu == 0 {
                    Functions::say_3(player, n, &arr!([s("Lets have a look then")])).await;
                    player.set_accessing_shop(&self.f().shop.get());
                    ActionSender::show_shop(player, &self.f().shop.get());
                } else if menu == 1 {
                    Functions::say_3(player, n, &arr!([s("No thank you")])).await;
                }
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::SPICE_MERCHANT.id();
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
