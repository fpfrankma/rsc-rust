// Translated from com.openrsc.server.plugins.authentic.npcs.ardougne.east.KingLathasKeeper by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub KingLathasKeeper(KingLathasKeeperFields): AbstractShop, "com.openrsc.server.plugins.authentic.npcs.ardougne.east.KingLathasKeeper" [] {
        shop: Shop,
    }
    methods {
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| KingLathasKeeper::of(this).on_talk_npc(player, n);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| KingLathasKeeper::of(this).block_talk_npc(player, n);
        ABSTRACT_SHOP_GET_SHOPS: fn(&Obj, &World) -> Array<Shop> = |this, world| KingLathasKeeper::of(this).get_shops(world);
        ABSTRACT_SHOP_IS_MEMBERS: fn(&Obj) -> bool = |this| KingLathasKeeper::of(this).is_members();
        ABSTRACT_SHOP_GET_SHOP: fn(&Obj) -> Shop = |this| KingLathasKeeper::of(this).get_shop();
    }
}

impl KingLathasKeeper {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractShop::init(self);
        self.f().shop.set(Shop::new_6(false, 3000, 150, 50, 2, &arr!([Item::new_int_int(ItemId::BRONZE_ARROWS.id(), 200), Item::new_int_int(ItemId::CROSSBOW_BOLTS.id(), 150), Item::new_int_int(ItemId::SHORTBOW.id(), 4), Item::new_int_int(ItemId::LONGBOW.id(), 2), Item::new_int_int(ItemId::CROSSBOW.id(), 2), Item::new_int_int(ItemId::BRONZE_ARROW_HEADS.id(), 200), Item::new_int_int(ItemId::IRON_ARROW_HEADS.id(), 180), Item::new_int_int(ItemId::STEEL_ARROW_HEADS.id(), 160), Item::new_int_int(ItemId::MITHRIL_ARROW_HEADS.id(), 140), Item::new_int_int(ItemId::IRON_AXE.id(), 5), Item::new_int_int(ItemId::STEEL_AXE.id(), 3), Item::new_int_int(ItemId::IRON_BATTLE_AXE.id(), 5), Item::new_int_int(ItemId::STEEL_BATTLE_AXE.id(), 2), Item::new_int_int(ItemId::MITHRIL_BATTLE_AXE.id(), 1), Item::new_int_int(ItemId::BRONZE_2_HANDED_SWORD.id(), 4), Item::new_int_int(ItemId::IRON_2_HANDED_SWORD.id(), 3), Item::new_int_int(ItemId::STEEL_2_HANDED_SWORD.id(), 2), Item::new_int_int(ItemId::BLACK_2_HANDED_SWORD.id(), 1), Item::new_int_int(ItemId::MITHRIL_2_HANDED_SWORD.id(), 1), Item::new_int_int(ItemId::ADAMANTITE_2_HANDED_SWORD.id(), 1)])));
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::say_3(player, n, &arr!([s("hello")])).await;
            Functions::npcsay(player, n, &arr!([s("so are you looking to buy some weapons?"), s("king lathas keeps us very well stocked")])).await;
            let option: i32 = Functions::multi_3(player, n, &arr!([s("what do you have?"), s("no thanks")])).await;
            match option {
                0 => {
                    Functions::npcsay(player, n, &arr!([s("take a look")])).await;
                    player.set_accessing_shop(&self.f().shop.get());
                    ActionSender::show_shop(player, &self.f().shop.get());
                }
                _ => {}
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::SHOP_KEEPER_TRAINING_CAMP.id();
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
