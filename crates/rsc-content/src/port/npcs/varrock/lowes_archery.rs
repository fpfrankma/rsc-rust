// Translated from com.openrsc.server.plugins.authentic.npcs.varrock.LowesArchery by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub LowesArchery(LowesArcheryFields): AbstractShop, "com.openrsc.server.plugins.authentic.npcs.varrock.LowesArchery" [] {
        shop: Shop,
    }
    methods {
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, npc| LowesArchery::of(this).block_talk_npc(player, npc);
        ABSTRACT_SHOP_GET_SHOPS: fn(&Obj, &World) -> Array<Shop> = |this, world| LowesArchery::of(this).get_shops(world);
        ABSTRACT_SHOP_IS_MEMBERS: fn(&Obj) -> bool = |this| LowesArchery::of(this).is_members();
        ABSTRACT_SHOP_GET_SHOP: fn(&Obj) -> Shop = |this| LowesArchery::of(this).get_shop();
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, npc| LowesArchery::of(this).on_talk_npc(player, npc);
    }
}

impl LowesArchery {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractShop::init(self);
        self.f().shop.set(Shop::new_6(false, 3000, 100, 55, 1, &arr!([Item::new_int_int(ItemId::BRONZE_ARROWS.id(), 200), Item::new_int_int(ItemId::CROSSBOW_BOLTS.id(), 150), Item::new_int_int(ItemId::SHORTBOW.id(), 4), Item::new_int_int(ItemId::LONGBOW.id(), 2), Item::new_int_int(ItemId::CROSSBOW.id(), 2)])));
    }
    pub fn block_talk_npc(&self, player: &Player, npc: &Npc) -> bool {
        return npc.get_id() == NpcId::LOWE.id();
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
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, npc: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            RuneScript::npcsay(&arr!([s("Welcome to Lowe's Archery Store"), s("Do you want to see my wares?")])).await;
            let options: List<Str> = List::<Str>::new();
            options.add(&s("Yes please"));
            options.add(&s("No, I prefer to bash things close up"));
            let option: i32 = RuneScript::multi_2(false, &options.to_array()).await;
            if option == 0 {
                RuneScript::say(&arr!([s("Yes Please")])).await;
                player.set_accessing_shop(&self.f().shop.get());
                ActionSender::show_shop(player, &self.f().shop.get());
            } else if option == 1 {
                RuneScript::say(&arr!([s("No, I prefer to bash things close up")])).await;
            } else {
            }
        })
    }
}
