// Translated from com.openrsc.server.plugins.authentic.npcs.wilderness.banditcamp.Noterazzo by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Noterazzo(NoterazzoFields): AbstractShop, "com.openrsc.server.plugins.authentic.npcs.wilderness.banditcamp.Noterazzo" [] {
        shop: Shop,
    }
    methods {
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| Noterazzo::of(this).block_talk_npc(player, n);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| Noterazzo::of(this).on_talk_npc(player, n);
        ABSTRACT_SHOP_GET_SHOPS: fn(&Obj, &World) -> Array<Shop> = |this, world| Noterazzo::of(this).get_shops(world);
        ABSTRACT_SHOP_IS_MEMBERS: fn(&Obj) -> bool = |this| Noterazzo::of(this).is_members();
        ABSTRACT_SHOP_GET_SHOP: fn(&Obj) -> Shop = |this| Noterazzo::of(this).get_shop();
    }
}

impl Noterazzo {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractShop::init(self);
        self.f().shop.set(Shop::new_6(true, 12400, 90, 60, 3, &arr!([Item::new_int_int(ItemId::POT.id(), 3), Item::new_int_int(ItemId::JUG.id(), 2), Item::new_int_int(ItemId::TINDERBOX.id(), 2), Item::new_int_int(ItemId::CHISEL.id(), 2), Item::new_int_int(ItemId::HAMMER.id(), 5), Item::new_int_int(ItemId::BRONZE_PICKAXE.id(), 5), Item::new_int_int(ItemId::BRONZE_AXE.id(), 10)])));
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::NOTERAZZO.id();
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::NOTERAZZO.id() {
                Functions::npcsay(player, n, &arr!([s("Hey wanna trade?, I'll give the best deals you can find")])).await;
                let menu: i32 = Functions::multi_3(player, n, &arr!([s("Yes please"), s("No thankyou"), s("How can you afford to give such good deals?")])).await;
                if menu == 0 {
                    player.set_accessing_shop(&self.f().shop.get());
                    ActionSender::show_shop(player, &self.f().shop.get());
                } else if menu == 1 {
                } else if menu == 2 {
                    Functions::npcsay(player, n, &arr!([s("The general stores in Asgarnia and Misthalin are heavily taxed"), s("It really makes it hard for them to run an effective buisness"), s("For some reason taxmen don't visit my store")])).await;
                    player.message(&s("Noterazzo winks at you"));
                }
            }
        })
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
}
