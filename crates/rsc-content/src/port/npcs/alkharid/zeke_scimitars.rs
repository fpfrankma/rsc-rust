// Translated from com.openrsc.server.plugins.authentic.npcs.alkharid.ZekeScimitars by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub ZekeScimitars(ZekeScimitarsFields): AbstractShop, "com.openrsc.server.plugins.authentic.npcs.alkharid.ZekeScimitars" [] {
        shop: Shop,
    }
    methods {
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| ZekeScimitars::of(this).block_talk_npc(player, n);
        ABSTRACT_SHOP_GET_SHOPS: fn(&Obj, &World) -> Array<Shop> = |this, world| ZekeScimitars::of(this).get_shops(world);
        ABSTRACT_SHOP_IS_MEMBERS: fn(&Obj) -> bool = |this| ZekeScimitars::of(this).is_members();
        ABSTRACT_SHOP_GET_SHOP: fn(&Obj) -> Shop = |this| ZekeScimitars::of(this).get_shop();
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| ZekeScimitars::of(this).on_talk_npc(player, n);
    }
}

impl ZekeScimitars {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractShop::init(self);
        self.f().shop.set(Shop::new_6(false, 25000, 100, 55, 2, &arr!([Item::new_int_int(ItemId::BRONZE_SCIMITAR.id(), 5), Item::new_int_int(ItemId::IRON_SCIMITAR.id(), 3), Item::new_int_int(ItemId::STEEL_SCIMITAR.id(), 2), Item::new_int_int(ItemId::MITHRIL_SCIMITAR.id(), 1)])));
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::ZEKE.id();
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
            let mut options: Array<Str> = null();
            Functions::npcsay(player, n, &arr!([player.get_text(&s("ZekeAThousandGreetings"))])).await;
            if player.get_quest_stage(ServerConstantsQuests::FAMILY_CREST) <= 2 || player.get_quest_stage(ServerConstantsQuests::FAMILY_CREST) >= 5 {
                options = arr!([s("Do you want to trade?"), s("Nice cloak")]);
            } else {
                options = arr!([s("Do you want to trade?"), s("Nice cloak"), s("I'm in search of a man named adam fitzharmon")]);
            }
            let option: i32 = Functions::multi_3(player, n, &options).await;
            if option == 0 {
                Functions::npcsay(player, n, &arr!([s("Yes, certainly"), s("I deal in scimitars")])).await;
                player.set_accessing_shop(&self.f().shop.get());
                ActionSender::show_shop(player, &self.f().shop.get());
            } else if option == 1 {
                Functions::npcsay(player, n, &arr!([s("Thank you")])).await;
            } else if option == 2 {
                Functions::npcsay(player, n, &arr!([s("I haven't seen him"), s("I'm sure if he's been to Al Kharid recently"), s("Someone around here will have seen him though")])).await;
            }
        })
    }
}
