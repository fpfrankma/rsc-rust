// Translated from com.openrsc.server.plugins.authentic.npcs.grandtree.BlurberryBarman by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub BlurberryBarman(BlurberryBarmanFields): AbstractShop, "com.openrsc.server.plugins.authentic.npcs.grandtree.BlurberryBarman" [] {
        shop: Shop,
    }
    methods {
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| BlurberryBarman::of(this).on_talk_npc(player, n);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| BlurberryBarman::of(this).block_talk_npc(player, n);
        ABSTRACT_SHOP_GET_SHOPS: fn(&Obj, &World) -> Array<Shop> = |this, world| BlurberryBarman::of(this).get_shops(world);
        ABSTRACT_SHOP_IS_MEMBERS: fn(&Obj) -> bool = |this| BlurberryBarman::of(this).is_members();
        ABSTRACT_SHOP_GET_SHOP: fn(&Obj) -> Shop = |this| BlurberryBarman::of(this).get_shop();
    }
}

impl BlurberryBarman {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractShop::init(self);
        self.f().shop.set(Shop::new_6(false, 3000, 100, 25, 1, &arr!([Item::new_int_int(ItemId::BLURBERRY_BARMAN_FRUIT_BLAST.id(), 10), Item::new_int_int(ItemId::BLURBERRY_BARMAN_BLURBERRY_SPECIAL.id(), 10), Item::new_int_int(ItemId::BLURBERRY_BARMAN_WIZARD_BLIZZARD.id(), 10), Item::new_int_int(ItemId::BLURBERRY_BARMAN_PINEAPPLE_PUNCH.id(), 10), Item::new_int_int(ItemId::BLURBERRY_BARMAN_SGG.id(), 10), Item::new_int_int(ItemId::BLURBERRY_BARMAN_CHOCOLATE_SATURDAY.id(), 10), Item::new_int_int(ItemId::BLURBERRY_BARMAN_DRUNK_DRAGON.id(), 10)])));
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, n, &arr!([s("good day to you"), s("can i get you drink?")])).await;
            let opt: i32 = Functions::multi_4(player, n, false, &arr!([s("what do you have?"), s("no thanks")])).await;
            if opt == 0 {
                Functions::say_3(player, n, &arr!([s("what do you have")])).await;
                Functions::npcsay(player, n, &arr!([s("take a look")])).await;
                player.set_accessing_shop(&self.f().shop.get());
                ActionSender::show_shop(player, &self.f().shop.get());
            } else if opt == 1 {
                Functions::say_3(player, n, &arr!([s("no thanks")])).await;
                Functions::npcsay(player, n, &arr!([s("ok, take it easy")])).await;
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::BLURBERRY_BARMAN.id();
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
