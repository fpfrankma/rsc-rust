// Translated from com.openrsc.server.plugins.authentic.npcs.catherby.HicktonArcheryShop by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub HicktonArcheryShop(HicktonArcheryShopFields): AbstractShop, "com.openrsc.server.plugins.authentic.npcs.catherby.HicktonArcheryShop" [] {
        shop: Shop,
    }
    methods {
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| HicktonArcheryShop::of(this).block_talk_npc(player, n);
        ABSTRACT_SHOP_GET_SHOPS: fn(&Obj, &World) -> Array<Shop> = |this, world| HicktonArcheryShop::of(this).get_shops(world);
        ABSTRACT_SHOP_IS_MEMBERS: fn(&Obj) -> bool = |this| HicktonArcheryShop::of(this).is_members();
        ABSTRACT_SHOP_GET_SHOP: fn(&Obj) -> Shop = |this| HicktonArcheryShop::of(this).get_shop();
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| HicktonArcheryShop::of(this).on_talk_npc(player, n);
    }
}

impl HicktonArcheryShop {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractShop::init(self);
        self.f().shop.set(Shop::new_6(false, 10000, 100, 80, 1, &arr!([Item::new_int_int(ItemId::CROSSBOW_BOLTS.id(), 200), Item::new_int_int(ItemId::BRONZE_ARROWS.id(), 200), Item::new_int_int(ItemId::IRON_ARROWS.id(), 200), Item::new_int_int(ItemId::STEEL_ARROWS.id(), 0), Item::new_int_int(ItemId::MITHRIL_ARROWS.id(), 0), Item::new_int_int(ItemId::ADAMANTITE_ARROWS.id(), 0), Item::new_int_int(ItemId::RUNE_ARROWS.id(), 0), Item::new_int_int(ItemId::BRONZE_ARROW_HEADS.id(), 200), Item::new_int_int(ItemId::IRON_ARROW_HEADS.id(), 180), Item::new_int_int(ItemId::STEEL_ARROW_HEADS.id(), 160), Item::new_int_int(ItemId::MITHRIL_ARROW_HEADS.id(), 140), Item::new_int_int(ItemId::ADAMANTITE_ARROW_HEADS.id(), 120), Item::new_int_int(ItemId::RUNE_ARROW_HEADS.id(), 100), Item::new_int_int(ItemId::SHORTBOW.id(), 4), Item::new_int_int(ItemId::LONGBOW.id(), 2), Item::new_int_int(ItemId::CROSSBOW.id(), 2), Item::new_int_int(ItemId::OAK_SHORTBOW.id(), 4), Item::new_int_int(ItemId::OAK_LONGBOW.id(), 4)])));
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::HICKTON.id();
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
            Functions::npcsay(player, n, &arr!([s("Welcome to Hickton's Archery Store"), s("Do you want to see my wares?")])).await;
            let choices: List<Str> = List::<Str>::new();
            choices.add(&s("Yes please"));
            choices.add(&s("No, I prefer to bash things close up"));
            let option: i32 = Functions::multi_4(player, n, false, &choices.to_array()).await;
            if option == 0 {
                Functions::say_3(player, n, &arr!([s("Yes Please")])).await;
                player.set_accessing_shop(&self.f().shop.get());
                ActionSender::show_shop(player, &self.f().shop.get());
            } else if option == 1 {
                Functions::say_3(player, n, &arr!([s("No, I prefer to bash things close up")])).await;
            } else if option == 2 {
            }
        })
    }
}
