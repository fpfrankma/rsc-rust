// Translated from com.openrsc.server.plugins.authentic.npcs.portsarim.BriansBattleAxes by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub BriansBattleAxes(BriansBattleAxesFields): AbstractShop, "com.openrsc.server.plugins.authentic.npcs.portsarim.BriansBattleAxes" [] {
        shop: Shop,
    }
    methods {
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| BriansBattleAxes::of(this).block_talk_npc(player, n);
        ABSTRACT_SHOP_GET_SHOPS: fn(&Obj, &World) -> Array<Shop> = |this, world| BriansBattleAxes::of(this).get_shops(world);
        ABSTRACT_SHOP_IS_MEMBERS: fn(&Obj) -> bool = |this| BriansBattleAxes::of(this).is_members();
        ABSTRACT_SHOP_GET_SHOP: fn(&Obj) -> Shop = |this| BriansBattleAxes::of(this).get_shop();
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| BriansBattleAxes::of(this).on_talk_npc(player, n);
    }
}

impl BriansBattleAxes {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractShop::init(self);
        self.f().shop.set(Shop::new_6(false, 15000, 100, 55, 1, &arr!([Item::new_int_int(ItemId::BRONZE_BATTLE_AXE.id(), 4), Item::new_int_int(ItemId::IRON_BATTLE_AXE.id(), 3), Item::new_int_int(ItemId::STEEL_BATTLE_AXE.id(), 2), Item::new_int_int(ItemId::BLACK_BATTLE_AXE.id(), 1), Item::new_int_int(ItemId::MITHRIL_BATTLE_AXE.id(), 1), Item::new_int_int(ItemId::ADAMANTITE_BATTLE_AXE.id(), 1)])));
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::BRIAN.id();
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
            Functions::npcsay(player, n, &arr!([s("ello")])).await;
            let option: i32 = Functions::multi_4(player, n, false, &arr!([s("So are you selling something?"), s("ello")])).await;
            match option {
                0 => {
                    Functions::say_3(player, n, &arr!([s("So are you selling something?")])).await;
                    Functions::npcsay(player, n, &arr!([s("Yep take a look at these great axes")])).await;
                    player.set_accessing_shop(&self.f().shop.get());
                    ActionSender::show_shop(player, &self.f().shop.get());
                }
                1 => {
                    Functions::say_3(player, n, &arr!([s("Ello")])).await;
                }
                _ => {}
            }
        })
    }
}
