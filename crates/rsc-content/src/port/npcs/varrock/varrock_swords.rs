// Translated from com.openrsc.server.plugins.authentic.npcs.varrock.VarrockSwords by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub VarrockSwords(VarrockSwordsFields): AbstractShop, "com.openrsc.server.plugins.authentic.npcs.varrock.VarrockSwords" [] {
        shop: Shop,
    }
    methods {
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| VarrockSwords::of(this).block_talk_npc(player, n);
        ABSTRACT_SHOP_GET_SHOPS: fn(&Obj, &World) -> Array<Shop> = |this, world| VarrockSwords::of(this).get_shops(world);
        ABSTRACT_SHOP_IS_MEMBERS: fn(&Obj) -> bool = |this| VarrockSwords::of(this).is_members();
        ABSTRACT_SHOP_GET_SHOP: fn(&Obj) -> Shop = |this| VarrockSwords::of(this).get_shop();
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| VarrockSwords::of(this).on_talk_npc(player, n);
    }
}

impl VarrockSwords {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractShop::init(self);
        self.f().shop.set(Shop::new_6(false, 30000, 100, 60, 2, &arr!([Item::new_int_int(ItemId::BRONZE_SHORT_SWORD.id(), 5), Item::new_int_int(ItemId::IRON_SHORT_SWORD.id(), 4), Item::new_int_int(ItemId::STEEL_SHORT_SWORD.id(), 4), Item::new_int_int(ItemId::BLACK_SHORT_SWORD.id(), 3), Item::new_int_int(ItemId::MITHRIL_SHORT_SWORD.id(), 3), Item::new_int_int(ItemId::ADAMANTITE_SHORT_SWORD.id(), 2), Item::new_int_int(ItemId::BRONZE_LONG_SWORD.id(), 4), Item::new_int_int(ItemId::IRON_LONG_SWORD.id(), 3), Item::new_int_int(ItemId::STEEL_LONG_SWORD.id(), 3), Item::new_int_int(ItemId::BLACK_LONG_SWORD.id(), 2), Item::new_int_int(ItemId::MITHRIL_LONG_SWORD.id(), 2), Item::new_int_int(ItemId::ADAMANTITE_LONG_SWORD.id(), 1), Item::new_int_int(ItemId::BRONZE_DAGGER.id(), 10), Item::new_int_int(ItemId::IRON_DAGGER.id(), 6), Item::new_int_int(ItemId::STEEL_DAGGER.id(), 5), Item::new_int_int(ItemId::BLACK_DAGGER.id(), 4), Item::new_int_int(ItemId::MITHRIL_DAGGER.id(), 3), Item::new_int_int(ItemId::ADAMANTITE_DAGGER.id(), 2)])));
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::SHOPKEEPER_VARROCK_SWORD.id() || n.get_id() == NpcId::SHOP_ASSISTANT_VARROCK_SWORD.id();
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
            if n.get_id() == NpcId::SHOPKEEPER_VARROCK_SWORD.id() || n.get_id() == NpcId::SHOP_ASSISTANT_VARROCK_SWORD.id() {
                Functions::npcsay(player, n, &arr!([s("Hello bold adventurer"), s("Can I interest you in some swords?")])).await;
                let options: Array<Str> = arr!([s("Yes please"), s("No, I'm OK for swords right now")]);
                let option: i32 = Functions::multi_3(player, n, &options).await;
                match option {
                    0 => {
                        player.set_accessing_shop(&self.f().shop.get());
                        ActionSender::show_shop(player, &self.f().shop.get());
                    }
                    1 => {
                        Functions::npcsay(player, n, &arr!([s("Come back if you need any")])).await;
                    }
                    _ => {}
                }
            }
        })
    }
}
