// Translated from com.openrsc.server.plugins.authentic.npcs.falador.HerquinGems by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub HerquinGems(HerquinGemsFields): AbstractShop, "com.openrsc.server.plugins.authentic.npcs.falador.HerquinGems" [] {
        shop: Shop,
    }
    methods {
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| HerquinGems::of(this).block_talk_npc(player, n);
        ABSTRACT_SHOP_GET_SHOPS: fn(&Obj, &World) -> Array<Shop> = |this, world| HerquinGems::of(this).get_shops(world);
        ABSTRACT_SHOP_IS_MEMBERS: fn(&Obj) -> bool = |this| HerquinGems::of(this).is_members();
        ABSTRACT_SHOP_GET_SHOP: fn(&Obj) -> Shop = |this| HerquinGems::of(this).get_shop();
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| HerquinGems::of(this).on_talk_npc(player, n);
    }
}

impl HerquinGems {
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
        return n.get_id() == NpcId::HERQUIN.id();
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
            let option: i32 = Functions::multi_4(player, n, false, &arr!([s("Do you wish to trade?"), s("Sorry i don't want to talk to you actually")])).await;
            if option == 0 {
                Functions::say_3(player, n, &arr!([s("Do you wish to trade?")])).await;
                Functions::npcsay(player, n, &arr!([s("Why yes this a jewel shop after all")])).await;
                player.set_accessing_shop(&self.get_shop_1(&player.get_world()));
                ActionSender::show_shop(player, &self.get_shop_1(&player.get_world()));
            } else if option == 1 {
                Functions::say_3(player, n, &arr!([s("Sorry I don't want to talk to you actually")])).await;
            }
        })
    }
    pub fn get_shop_1(&self, world: &World) -> Shop {
        if self.f().shop.get().is_null() {
            self.f().shop.set(Shop::new_6(false, 60000 * 10, 100, 70, 3, &arr!([Item::new_int_int(ItemId::UNCUT_SAPPHIRE.id(), 1), Item::new_int_int(ItemId::UNCUT_EMERALD.id(), 0), Item::new_int_int(ItemId::UNCUT_RUBY.id(), 0), Item::new_int_int(ItemId::UNCUT_DIAMOND.id(), 0), Item::new_int_int(ItemId::SAPPHIRE.id(), 1), Item::new_int_int(ItemId::EMERALD.id(), 0), Item::new_int_int(ItemId::RUBY.id(), 0), Item::new_int_int(ItemId::DIAMOND.id(), 0)])));
        }
        return self.f().shop.get();
    }
}
