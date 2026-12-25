// Translated from com.openrsc.server.plugins.authentic.npcs.khazard.FishingTrawlerGeneralStore by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub FishingTrawlerGeneralStore(FishingTrawlerGeneralStoreFields): AbstractShop, "com.openrsc.server.plugins.authentic.npcs.khazard.FishingTrawlerGeneralStore" [] {
        shop: Shop,
    }
    methods {
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| FishingTrawlerGeneralStore::of(this).on_talk_npc(player, n);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| FishingTrawlerGeneralStore::of(this).block_talk_npc(player, n);
        ABSTRACT_SHOP_GET_SHOPS: fn(&Obj, &World) -> Array<Shop> = |this, world| FishingTrawlerGeneralStore::of(this).get_shops(world);
        ABSTRACT_SHOP_IS_MEMBERS: fn(&Obj) -> bool = |this| FishingTrawlerGeneralStore::of(this).is_members();
        ABSTRACT_SHOP_GET_SHOP: fn(&Obj) -> Shop = |this| FishingTrawlerGeneralStore::of(this).get_shop();
    }
}

impl FishingTrawlerGeneralStore {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractShop::init(self);
        self.f().shop.set(Shop::new_6(true, 3000, 130, 40, 3, &arr!([Item::new_int_int(ItemId::BRONZE_PICKAXE.id(), 5), Item::new_int_int(ItemId::POT.id(), 3), Item::new_int_int(ItemId::JUG.id(), 2), Item::new_int_int(ItemId::SHEARS.id(), 2), Item::new_int_int(ItemId::BUCKET.id(), 2), Item::new_int_int(ItemId::TINDERBOX.id(), 2), Item::new_int_int(ItemId::CHISEL.id(), 2), Item::new_int_int(ItemId::HAMMER.id(), 5), Item::new_int_int(ItemId::ROPE.id(), 30), Item::new_int_int(ItemId::POT_OF_FLOUR.id(), 30), Item::new_int_int(ItemId::BAILING_BUCKET.id(), 30), Item::new_int_int(ItemId::SWAMP_PASTE.id(), 30)])));
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, n, &arr!([s("Can I help you at all?")])).await;
            let option: i32 = Functions::multi_3(player, n, &arr!([s("Yes please. What are you selling?"), s("No thanks")])).await;
            match option {
                0 => {
                    Functions::npcsay(player, n, &arr!([s("Take a look")])).await;
                    player.set_accessing_shop(&self.f().shop.get());
                    ActionSender::show_shop(player, &self.f().shop.get());
                }
                _ => {}
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::SHOPKEEPER_PORTKHAZARD.id();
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
