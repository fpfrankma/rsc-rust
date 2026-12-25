// Translated from com.openrsc.server.plugins.authentic.npcs.falador.CassieShields by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub CassieShields(CassieShieldsFields): AbstractShop, "com.openrsc.server.plugins.authentic.npcs.falador.CassieShields" [] {
        shop: Shop,
    }
    methods {
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| CassieShields::of(this).block_talk_npc(player, n);
        ABSTRACT_SHOP_GET_SHOPS: fn(&Obj, &World) -> Array<Shop> = |this, world| CassieShields::of(this).get_shops(world);
        ABSTRACT_SHOP_IS_MEMBERS: fn(&Obj) -> bool = |this| CassieShields::of(this).is_members();
        ABSTRACT_SHOP_GET_SHOP: fn(&Obj) -> Shop = |this| CassieShields::of(this).get_shop();
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| CassieShields::of(this).on_talk_npc(player, n);
    }
}

impl CassieShields {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractShop::init(self);
        self.f().shop.set(null());
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::CASSIE.id();
    }
    pub fn get_shops(&self, world: &World) -> Array<Shop> {
        return arr!([self.get_shop_1(world)]);
    }
    pub fn is_members(&self) -> bool {
        return false;
    }
    pub fn get_shop(&self) -> Shop {
        return self.f().shop.get();
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::CASSIE.id() {
                Functions::say_3(player, n, &arr!([s("What wares are you selling?")])).await;
                Functions::npcsay(player, n, &arr!([s("I buy and sell shields"), s("Do you want to trade?")])).await;
                let option: i32 = Functions::multi_3(player, n, &arr!([s("Yes please"), s("No thank you")])).await;
                if option == 0 {
                    player.set_accessing_shop(&self.get_shop_1(&player.get_world()));
                    ActionSender::show_shop(player, &self.get_shop_1(&player.get_world()));
                }
            }
        })
    }
    pub fn get_shop_1(&self, world: &World) -> Shop {
        if self.f().shop.get().is_null() {
            self.f().shop.set(Shop::new_6(false, 25000, 100, 60, 2, &arr!([Item::new_int_int(ItemId::WOODEN_SHIELD.id(), 5), Item::new_int_int(ItemId::BRONZE_SQUARE_SHIELD.id(), 3), Item::new_int_int(ItemId::BRONZE_KITE_SHIELD.id(), 3), Item::new_int_int(ItemId::IRON_SQUARE_SHIELD.id(), 2), Item::new_int_int(ItemId::IRON_KITE_SHIELD.id(), 0), Item::new_int_int(ItemId::STEEL_SQUARE_SHIELD.id(), 0), Item::new_int_int(ItemId::STEEL_KITE_SHIELD.id(), 0), Item::new_int_int(ItemId::MITHRIL_SQUARE_SHIELD.id(), 0)])));
        }
        return self.f().shop.get();
    }
}
