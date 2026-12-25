// Translated from com.openrsc.server.plugins.authentic.npcs.grandtree.Gulluck by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Gulluck(GulluckFields): AbstractShop, "com.openrsc.server.plugins.authentic.npcs.grandtree.Gulluck" [] {
        shop: Shop,
    }
    methods {
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| Gulluck::of(this).on_talk_npc(player, n);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| Gulluck::of(this).block_talk_npc(player, n);
        ABSTRACT_SHOP_GET_SHOPS: fn(&Obj, &World) -> Array<Shop> = |this, world| Gulluck::of(this).get_shops(world);
        ABSTRACT_SHOP_IS_MEMBERS: fn(&Obj) -> bool = |this| Gulluck::of(this).is_members();
        ABSTRACT_SHOP_GET_SHOP: fn(&Obj) -> Shop = |this| Gulluck::of(this).get_shop();
    }
}

impl Gulluck {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractShop::init(self);
        self.f().shop.set(Shop::new_6(false, 3000, 100, 25, 1, &arr!([Item::new_int_int(ItemId::BRONZE_ARROWS.id(), 200), Item::new_int_int(ItemId::CROSSBOW_BOLTS.id(), 150), Item::new_int_int(ItemId::OYSTER_PEARL_BOLTS.id(), 1), Item::new_int_int(ItemId::SHORTBOW.id(), 4), Item::new_int_int(ItemId::LONGBOW.id(), 2), Item::new_int_int(ItemId::CROSSBOW.id(), 2), Item::new_int_int(ItemId::BRONZE_ARROW_HEADS.id(), 200), Item::new_int_int(ItemId::IRON_ARROW_HEADS.id(), 180), Item::new_int_int(ItemId::STEEL_ARROW_HEADS.id(), 160), Item::new_int_int(ItemId::MITHRIL_ARROW_HEADS.id(), 140), Item::new_int_int(ItemId::IRON_AXE.id(), 5), Item::new_int_int(ItemId::STEEL_AXE.id(), 3), Item::new_int_int(ItemId::IRON_BATTLE_AXE.id(), 5), Item::new_int_int(ItemId::STEEL_BATTLE_AXE.id(), 2), Item::new_int_int(ItemId::MITHRIL_BATTLE_AXE.id(), 1), Item::new_int_int(ItemId::BRONZE_2_HANDED_SWORD.id(), 4), Item::new_int_int(ItemId::IRON_2_HANDED_SWORD.id(), 3), Item::new_int_int(ItemId::STEEL_2_HANDED_SWORD.id(), 2), Item::new_int_int(ItemId::BLACK_2_HANDED_SWORD.id(), 1), Item::new_int_int(ItemId::MITHRIL_2_HANDED_SWORD.id(), 1), Item::new_int_int(ItemId::ADAMANTITE_2_HANDED_SWORD.id(), 1)])));
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::GULLUCK.id() {
                Functions::say_3(player, n, &arr!([s("hello")])).await;
                Functions::npcsay(player, n, &arr!([s("good day brave adventurer"), s("could i interest you in my fine selection of weapons?")])).await;
                let option: i32 = Functions::multi_3(player, n, &arr!([s("i'll take a look"), s("no thanks")])).await;
                match option {
                    0 => {
                        player.set_accessing_shop(&self.f().shop.get());
                        ActionSender::show_shop(player, &self.f().shop.get());
                    }
                    1 => {
                        Functions::npcsay(player, n, &arr!([s("grrrr")])).await;
                    }
                    _ => {}
                }
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::GULLUCK.id();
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
