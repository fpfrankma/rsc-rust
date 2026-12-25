// Translated from com.openrsc.server.plugins.authentic.npcs.ardougne.west.Chadwell by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Chadwell(ChadwellFields): AbstractShop, "com.openrsc.server.plugins.authentic.npcs.ardougne.west.Chadwell" [] {
        shop: Shop,
    }
    methods {
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| Chadwell::of(this).on_talk_npc(player, n);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| Chadwell::of(this).block_talk_npc(player, n);
        ABSTRACT_SHOP_GET_SHOPS: fn(&Obj, &World) -> Array<Shop> = |this, world| Chadwell::of(this).get_shops(world);
        ABSTRACT_SHOP_IS_MEMBERS: fn(&Obj) -> bool = |this| Chadwell::of(this).is_members();
        ABSTRACT_SHOP_GET_SHOP: fn(&Obj) -> Shop = |this| Chadwell::of(this).get_shop();
    }
}

impl Chadwell {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractShop::init(self);
        self.f().shop.set(Shop::new_6(true, 3000, 130, 40, 3, &arr!([Item::new_int_int(ItemId::ROPE.id(), 7), Item::new_int_int(ItemId::BRONZE_PICKAXE.id(), 10), Item::new_int_int(ItemId::SALMON.id(), 2), Item::new_int_int(ItemId::BUCKET.id(), 2), Item::new_int_int(ItemId::TINDERBOX.id(), 10), Item::new_int_int(ItemId::MEAT_PIE.id(), 2), Item::new_int_int(ItemId::HAMMER.id(), 5), Item::new_int_int(ItemId::BREAD.id(), 10), Item::new_int_int(ItemId::BOOTS.id(), 10), Item::new_int_int(ItemId::POT.id(), 3), Item::new_int_int(ItemId::COOKEDMEAT.id(), 2), Item::new_int_int(ItemId::LONGBOW.id(), 2), Item::new_int_int(ItemId::BRONZE_ARROWS.id(), 200), Item::new_int_int(ItemId::SLEEPING_BAG.id(), 10)])));
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::say_3(player, n, &arr!([s("hello there")])).await;
            Functions::npcsay(player, n, &arr!([s("good day, what can i get you?")])).await;
            let options: i32 = Functions::multi_4(player, n, false, &arr!([s("nothing thanks, just browsing"), s("lets see what you've got")])).await;
            if options == 0 {
                Functions::say_3(player, n, &arr!([s("nothing thanks")])).await;
                Functions::npcsay(player, n, &arr!([s("ok then")])).await;
            }
            if options == 1 {
                Functions::say_3(player, n, &arr!([s("let's see what you've got then")])).await;
                player.set_accessing_shop(&self.f().shop.get());
                ActionSender::show_shop(player, &self.f().shop.get());
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::CHADWELL.id();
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
