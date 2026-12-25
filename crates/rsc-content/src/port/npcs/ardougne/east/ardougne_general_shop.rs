// Translated from com.openrsc.server.plugins.authentic.npcs.ardougne.east.ArdougneGeneralShop by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub ArdougneGeneralShop(ArdougneGeneralShopFields): AbstractShop, "com.openrsc.server.plugins.authentic.npcs.ardougne.east.ArdougneGeneralShop" [] {
        shop: Shop,
    }
    methods {
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| ArdougneGeneralShop::of(this).block_talk_npc(player, n);
        ABSTRACT_SHOP_GET_SHOPS: fn(&Obj, &World) -> Array<Shop> = |this, world| ArdougneGeneralShop::of(this).get_shops(world);
        ABSTRACT_SHOP_IS_MEMBERS: fn(&Obj) -> bool = |this| ArdougneGeneralShop::of(this).is_members();
        ABSTRACT_SHOP_GET_SHOP: fn(&Obj) -> Shop = |this| ArdougneGeneralShop::of(this).get_shop();
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| ArdougneGeneralShop::of(this).on_talk_npc(player, n);
    }
}

impl ArdougneGeneralShop {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractShop::init(self);
        self.f().shop.set(Shop::new_6(true, 15000, 130, 40, 3, &arr!([Item::new_int_int(ItemId::VIAL.id(), 10), Item::new_int_int(ItemId::BRONZE_PICKAXE.id(), 2), Item::new_int_int(ItemId::IRON_AXE.id(), 2), Item::new_int_int(ItemId::COOKEDMEAT.id(), 2), Item::new_int_int(ItemId::TINDERBOX.id(), 2), Item::new_int_int(ItemId::BALL_OF_WOOL.id(), 2), Item::new_int_int(ItemId::BRONZE_ARROWS.id(), 30), Item::new_int_int(ItemId::ROPE.id(), 1), Item::new_int_int(ItemId::PAPYRUS.id(), 50), Item::new_int_int(ItemId::SLEEPING_BAG.id(), 10)])));
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::KORTAN.id() || n.get_id() == NpcId::AEMAD.id();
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
            Functions::npcsay(player, n, &arr!([s("Hello you look like a bold adventurer"), s("You've come to the right place for adventurer's equipment")])).await;
            let option: i32 = Functions::multi_4(player, n, false, &arr!([s("Oh that sounds intersting"), s("No I've come to the wrong place")])).await;
            if option == 0 {
                Functions::say_3(player, n, &arr!([s("Oh that sounds interesting")])).await;
                player.set_accessing_shop(&self.f().shop.get());
                ActionSender::show_shop(player, &self.f().shop.get());
            } else if option == 1 {
                Functions::say_3(player, n, &arr!([s("No I've come to the wrong place")])).await;
                Functions::npcsay(player, n, &arr!([s("Hmph")])).await;
            }
        })
    }
}
