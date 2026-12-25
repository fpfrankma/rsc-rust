// Translated from com.openrsc.server.plugins.authentic.npcs.catherby.HarrysFishingShack by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub HarrysFishingShack(HarrysFishingShackFields): AbstractShop, "com.openrsc.server.plugins.authentic.npcs.catherby.HarrysFishingShack" [] {
        shop: Shop,
    }
    methods {
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| HarrysFishingShack::of(this).block_talk_npc(player, n);
        ABSTRACT_SHOP_GET_SHOPS: fn(&Obj, &World) -> Array<Shop> = |this, world| HarrysFishingShack::of(this).get_shops(world);
        ABSTRACT_SHOP_IS_MEMBERS: fn(&Obj) -> bool = |this| HarrysFishingShack::of(this).is_members();
        ABSTRACT_SHOP_GET_SHOP: fn(&Obj) -> Shop = |this| HarrysFishingShack::of(this).get_shop();
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| HarrysFishingShack::of(this).on_talk_npc(player, n);
    }
}

impl HarrysFishingShack {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractShop::init(self);
        self.f().shop.set(Shop::new_6(false, 3000, 100, 70, 2, &arr!([Item::new_int_int(ItemId::NET.id(), 3), Item::new_int_int(ItemId::FISHING_ROD.id(), 3), Item::new_int_int(ItemId::HARPOON.id(), 2), Item::new_int_int(ItemId::LOBSTER_POT.id(), 2), Item::new_int_int(ItemId::FISHING_BAIT.id(), 200), Item::new_int_int(ItemId::BIG_NET.id(), 5), Item::new_int_int(ItemId::RAW_SHRIMP.id(), 0), Item::new_int_int(ItemId::RAW_SARDINE.id(), 0), Item::new_int_int(ItemId::RAW_HERRING.id(), 0), Item::new_int_int(ItemId::RAW_MACKEREL.id(), 0), Item::new_int_int(ItemId::RAW_COD.id(), 0), Item::new_int_int(ItemId::RAW_ANCHOVIES.id(), 0), Item::new_int_int(ItemId::RAW_TUNA.id(), 0), Item::new_int_int(ItemId::RAW_LOBSTER.id(), 0), Item::new_int_int(ItemId::RAW_BASS.id(), 0), Item::new_int_int(ItemId::RAW_SWORDFISH.id(), 0), Item::new_int_int(ItemId::RAW_SHARK.id(), 0)])));
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::HARRY.id();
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
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, n, &arr!([s("Welcome you can buy fishing equipment at my store"), s("We'll also buy fish that you catch off you")])).await;
            let option: i32 = Functions::multi_4(player, n, false, &arr!([s("Let's see what you've got then"), s("Sorry, I'm not interested")])).await;
            if option == 0 {
                Functions::say_3(player, n, &arr!([s("Let's see what you've got then")])).await;
                player.set_accessing_shop(&self.f().shop.get());
                ActionSender::show_shop(player, &self.f().shop.get());
            } else if option == 1 {
                Functions::say_3(player, n, &arr!([s("Sorry,I'm not interested")])).await;
            }
        })
    }
}
