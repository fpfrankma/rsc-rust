// Translated from com.openrsc.server.plugins.authentic.npcs.dwarvenmine.Drogo by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Drogo(DrogoFields): AbstractShop, "com.openrsc.server.plugins.authentic.npcs.dwarvenmine.Drogo" [] {
        shop: Shop,
    }
    methods {
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| Drogo::of(this).block_talk_npc(player, n);
        ABSTRACT_SHOP_GET_SHOPS: fn(&Obj, &World) -> Array<Shop> = |this, world| Drogo::of(this).get_shops(world);
        ABSTRACT_SHOP_IS_MEMBERS: fn(&Obj) -> bool = |this| Drogo::of(this).is_members();
        ABSTRACT_SHOP_GET_SHOP: fn(&Obj) -> Shop = |this| Drogo::of(this).get_shop();
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| Drogo::of(this).on_talk_npc(player, n);
    }
}

impl Drogo {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractShop::init(self);
        self.f().shop.set(Shop::new_6(false, 30000, 100, 70, 2, &arr!([Item::new_int_int(ItemId::HAMMER.id(), 4), Item::new_int_int(ItemId::BRONZE_PICKAXE.id(), 4), Item::new_int_int(ItemId::COPPER_ORE.id(), 0), Item::new_int_int(ItemId::TIN_ORE.id(), 0), Item::new_int_int(ItemId::IRON_ORE.id(), 0), Item::new_int_int(ItemId::COAL.id(), 0), Item::new_int_int(ItemId::BRONZE_BAR.id(), 0), Item::new_int_int(ItemId::IRON_BAR.id(), 0), Item::new_int_int(ItemId::GOLD_BAR.id(), 0)])));
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::DROGO.id();
    }
    pub fn get_shops(&self, world: &World) -> Array<Shop> {
        return arr!([self.f().shop.get()]);
    }
    pub fn is_members(&self) -> bool {
        return false;
    }
    pub fn get_shop(&self) -> Shop {
        return self.f().shop.get();
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, n, &arr!([s("Ello")])).await;
            let m: i32 = Functions::multi_4(player, n, false, &arr!([s("Do you want to trade?"), s("Hello shorty"), s("Why don't you ever restock ores and bars?")])).await;
            if m == 0 {
                Functions::say_3(player, n, &arr!([s("Do you want to trade?")])).await;
                Functions::npcsay(player, n, &arr!([s("Yeah sure, I run a mining store.")])).await;
                player.set_accessing_shop(&self.f().shop.get());
                ActionSender::show_shop(player, &self.f().shop.get());
            } else if m == 1 {
                Functions::say_3(player, n, &arr!([s("Hello Shorty.")])).await;
                Functions::npcsay(player, n, &arr!([s("I may be short, but at least I've got manners")])).await;
            } else if m == 2 {
                Functions::say_3(player, n, &arr!([s("Why don't you ever restock ores and bars?")])).await;
                Functions::npcsay(player, n, &arr!([s("The only ores and bars I sell are those sold to me")])).await;
            }
        })
    }
}
