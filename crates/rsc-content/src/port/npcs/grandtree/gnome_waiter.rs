// Translated from com.openrsc.server.plugins.authentic.npcs.grandtree.GnomeWaiter by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub GnomeWaiter(GnomeWaiterFields): AbstractShop, "com.openrsc.server.plugins.authentic.npcs.grandtree.GnomeWaiter" [] {
        shop: Shop,
    }
    methods {
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| GnomeWaiter::of(this).on_talk_npc(player, n);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| GnomeWaiter::of(this).block_talk_npc(player, n);
        ABSTRACT_SHOP_GET_SHOPS: fn(&Obj, &World) -> Array<Shop> = |this, world| GnomeWaiter::of(this).get_shops(world);
        ABSTRACT_SHOP_IS_MEMBERS: fn(&Obj) -> bool = |this| GnomeWaiter::of(this).is_members();
        ABSTRACT_SHOP_GET_SHOP: fn(&Obj) -> Shop = |this| GnomeWaiter::of(this).get_shop();
    }
}

impl GnomeWaiter {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractShop::init(self);
        self.f().shop.set(Shop::new_6(false, 30000, 100, 25, 1, &arr!([Item::new_int_int(ItemId::GNOME_WAITER_CHEESE_AND_TOMATO_BATTA.id(), 3), Item::new_int_int(ItemId::GNOME_WAITER_TOAD_BATTA.id(), 3), Item::new_int_int(ItemId::GNOME_WAITER_WORM_BATTA.id(), 3), Item::new_int_int(ItemId::GNOME_WAITER_FRUIT_BATTA.id(), 3), Item::new_int_int(ItemId::GNOME_WAITER_VEG_BATTA.id(), 3), Item::new_int_int(ItemId::GNOME_WAITER_CHOCOLATE_BOMB.id(), 3), Item::new_int_int(ItemId::GNOME_WAITER_VEGBALL.id(), 3), Item::new_int_int(ItemId::GNOME_WAITER_WORM_HOLE.id(), 3), Item::new_int_int(ItemId::GNOME_WAITER_TANGLED_TOADS_LEGS.id(), 3), Item::new_int_int(ItemId::GNOME_WAITER_CHOC_CRUNCHIES.id(), 4), Item::new_int_int(ItemId::GNOME_WAITER_WORM_CRUNCHIES.id(), 4), Item::new_int_int(ItemId::GNOME_WAITER_TOAD_CRUNCHIES.id(), 4), Item::new_int_int(ItemId::GNOME_WAITER_SPICE_CRUNCHIES.id(), 4)])));
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::say_3(player, n, &arr!([s("hello")])).await;
            Functions::npcsay(player, n, &arr!([s("good afternoon"), s("can i tempt you with our new menu?")])).await;
            let option: i32 = Functions::multi_3(player, n, &arr!([s("i'll take a look"), s("not really")])).await;
            match option {
                0 => {
                    Functions::npcsay(player, n, &arr!([s("i hope you like what you see")])).await;
                    player.set_accessing_shop(&self.f().shop.get());
                    ActionSender::show_shop(player, &self.f().shop.get());
                }
                1 => {
                    Functions::npcsay(player, n, &arr!([s("ok then, enjoy your stay")])).await;
                }
                _ => {}
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::GNOME_WAITER.id();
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
