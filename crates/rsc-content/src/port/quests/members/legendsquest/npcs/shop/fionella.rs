// Translated from com.openrsc.server.plugins.authentic.quests.members.legendsquest.npcs.shop.Fionella by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Fionella(FionellaFields): AbstractShop, "com.openrsc.server.plugins.authentic.quests.members.legendsquest.npcs.shop.Fionella" [] {
        shop: Shop,
    }
    methods {
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| Fionella::of(this).on_talk_npc(player, n);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| Fionella::of(this).block_talk_npc(player, n);
        ABSTRACT_SHOP_GET_SHOPS: fn(&Obj, &World) -> Array<Shop> = |this, world| Fionella::of(this).get_shops(world);
        ABSTRACT_SHOP_IS_MEMBERS: fn(&Obj) -> bool = |this| Fionella::of(this).is_members();
        ABSTRACT_SHOP_GET_SHOP: fn(&Obj) -> Shop = |this| Fionella::of(this).get_shop();
    }
}

impl Fionella {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractShop::init(self);
        self.f().shop.set(Shop::new_6(true, 20000, 155, 55, 13, &arr!([Item::new_int_int(ItemId::SWORDFISH.id(), 2), Item::new_int_int(ItemId::APPLE_PIE.id(), 5), Item::new_int_int(ItemId::SLEEPING_BAG.id(), 1), Item::new_int_int(ItemId::FULL_ATTACK_POTION.id(), 3), Item::new_int_int(ItemId::STEEL_ARROWS.id(), 50)])));
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::FIONELLA.id() {
                Functions::npcsay(player, n, &arr!([s("Can I help you at all?")])).await;
                let menu: i32 = Functions::multi_3(player, n, &arr!([s("Yes please. What are you selling?"), s("No thanks")])).await;
                if menu == 0 {
                    Functions::npcsay(player, n, &arr!([s("Take a look")])).await;
                    player.set_accessing_shop(&self.f().shop.get());
                    ActionSender::show_shop(player, &self.f().shop.get());
                }
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::FIONELLA.id();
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
