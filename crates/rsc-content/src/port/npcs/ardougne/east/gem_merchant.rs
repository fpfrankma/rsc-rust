// Translated from com.openrsc.server.plugins.authentic.npcs.ardougne.east.GemMerchant by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub GemMerchant(GemMerchantFields): AbstractShop, "com.openrsc.server.plugins.authentic.npcs.ardougne.east.GemMerchant" [] {
        shop: Shop,
    }
    methods {
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| GemMerchant::of(this).on_talk_npc(player, n);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| GemMerchant::of(this).block_talk_npc(player, n);
        ABSTRACT_SHOP_GET_SHOPS: fn(&Obj, &World) -> Array<Shop> = |this, world| GemMerchant::of(this).get_shops(world);
        ABSTRACT_SHOP_IS_MEMBERS: fn(&Obj) -> bool = |this| GemMerchant::of(this).is_members();
        ABSTRACT_SHOP_GET_SHOP: fn(&Obj) -> Shop = |this| GemMerchant::of(this).get_shop();
    }
}

impl GemMerchant {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractShop::init(self);
        self.f().shop.set(Shop::new_6(false, 60000 * 5, 150, 80, 3, &arr!([Item::new_int_int(ItemId::SAPPHIRE.id(), 2), Item::new_int_int(ItemId::EMERALD.id(), 1), Item::new_int_int(ItemId::RUBY.id(), 1), Item::new_int_int(ItemId::DIAMOND.id(), 0)])));
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if player.get_cache().has_key(&s("gemStolen")) && Instant::now().get_epoch_second() < player.get_cache().get_long(&s("gemStolen")) + 1200 {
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
                Functions::npcsay(player, n, &arr!([s("Here, look at my lovely gems")])).await;
                let menu: i32 = Functions::multi_4(player, n, false, &arr!([s("Ok show them to me"), s("I'm not interested thankyou")])).await;
                if menu == 0 {
                    Functions::say_3(player, n, &arr!([s("Ok show them to me")])).await;
                    player.set_accessing_shop(&self.f().shop.get());
                    ActionSender::show_shop(player, &self.f().shop.get());
                } else if menu == 1 {
                    Functions::say_3(player, n, &arr!([s("I'm not intersted thankyou")])).await;
                }
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::GEM_MERCHANT.id();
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
