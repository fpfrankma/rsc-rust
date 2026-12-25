// Translated from com.openrsc.server.plugins.authentic.npcs.alkharid.RanaelSkirt by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub RanaelSkirt(RanaelSkirtFields): AbstractShop, "com.openrsc.server.plugins.authentic.npcs.alkharid.RanaelSkirt" [] {
        shop: Shop,
    }
    methods {
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| RanaelSkirt::of(this).block_talk_npc(player, n);
        ABSTRACT_SHOP_GET_SHOPS: fn(&Obj, &World) -> Array<Shop> = |this, world| RanaelSkirt::of(this).get_shops(world);
        ABSTRACT_SHOP_IS_MEMBERS: fn(&Obj) -> bool = |this| RanaelSkirt::of(this).is_members();
        ABSTRACT_SHOP_GET_SHOP: fn(&Obj) -> Shop = |this| RanaelSkirt::of(this).get_shop();
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| RanaelSkirt::of(this).on_talk_npc(player, n);
    }
}

impl RanaelSkirt {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractShop::init(self);
        self.f().shop.set(Shop::new_6(false, 25000, 100, 65, 1, &arr!([Item::new_int_int(ItemId::BRONZE_PLATED_SKIRT.id(), 5), Item::new_int_int(ItemId::IRON_PLATED_SKIRT.id(), 3), Item::new_int_int(ItemId::STEEL_PLATED_SKIRT.id(), 2), Item::new_int_int(ItemId::BLACK_PLATED_SKIRT.id(), 1), Item::new_int_int(ItemId::MITHRIL_PLATED_SKIRT.id(), 1), Item::new_int_int(ItemId::ADAMANTITE_PLATED_SKIRT.id(), 1)])));
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::RANAEL.id();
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
            Functions::npcsay(player, n, &arr!([s("Do you want to buy any armoured skirts?"), s("Designed especially for ladies who like to fight")])).await;
            if player.get_quest_stage(ServerConstantsQuests::FAMILY_CREST) <= 2 || player.get_quest_stage(ServerConstantsQuests::FAMILY_CREST) >= 5 {
                options = arr!([s("Yes please"), s("No thank you that's not my scene")]);
            } else {
                options = arr!([s("Yes please"), s("No thank you that's not my scene"), s("I'm in search of a man named adam fitzharmon")]);
            }
            let option: i32 = Functions::multi_4(player, n, false, &options).await;
            if option == 0 {
                Functions::say_3(player, n, &arr!([s("Yes Please")])).await;
                player.set_accessing_shop(&self.f().shop.get());
                ActionSender::show_shop(player, &self.f().shop.get());
            } else if option == 1 {
                Functions::say_3(player, n, &arr!([s("No thank you that's not my scene")])).await;
            } else if option == 2 {
                Functions::say_3(player, n, &arr!([s("I'm in search of a man named adam fitzharmon")])).await;
                Functions::npcsay(player, n, &arr!([s("I haven't seen him"), s("I'm sure if he's been to Al Kharid recently"), s("Someone around here will have seen him though")])).await;
            }
        })
    }
}
