// Translated from com.openrsc.server.plugins.authentic.npcs.varrock.ZaffsStaffs by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub ZaffsStaffs(ZaffsStaffsFields): AbstractShop, "com.openrsc.server.plugins.authentic.npcs.varrock.ZaffsStaffs" [] {
        shop: Shop,
    }
    methods {
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| ZaffsStaffs::of(this).block_talk_npc(player, n);
        ABSTRACT_SHOP_GET_SHOPS: fn(&Obj, &World) -> Array<Shop> = |this, world| ZaffsStaffs::of(this).get_shops(world);
        ABSTRACT_SHOP_IS_MEMBERS: fn(&Obj) -> bool = |this| ZaffsStaffs::of(this).is_members();
        ABSTRACT_SHOP_GET_SHOP: fn(&Obj) -> Shop = |this| ZaffsStaffs::of(this).get_shop();
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| ZaffsStaffs::of(this).on_talk_npc(player, n);
    }
}

impl ZaffsStaffs {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractShop::init(self);
        self.f().shop.set(null());
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::ZAFF.id();
    }
    pub fn get_shops(&self, world: &World) -> Array<Shop> {
        return arr!([self.get_shop_1(world)]);
    }
    pub fn is_members(&self) -> bool {
        return false;
    }
    pub fn get_shop(&self) -> Shop {
        return self.f().shop.get();
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, n, &arr!([s("Would you like to buy or sell some staffs?")])).await;
            let option: i32 = Functions::multi_3(player, n, &arr!([s("Yes please"), s("No, thank you")])).await;
            if option == 0 {
                player.set_accessing_shop(&self.get_shop_1(&player.get_world()));
                ActionSender::show_shop(player, &self.get_shop_1(&player.get_world()));
            }
        })
    }
    pub fn get_shop_1(&self, world: &World) -> Shop {
        if self.f().shop.get().is_null() {
            self.f().shop.set(if world.get_server().get_config().f().member_world.get() { Shop::new_6(false, 30000, 100, 55, 2, &arr!([Item::new_int_int(ItemId::BATTLESTAFF.id(), 5), Item::new_int_int(ItemId::STAFF.id(), 5), Item::new_int_int(ItemId::MAGIC_STAFF.id(), 5), Item::new_int_int(ItemId::STAFF_OF_AIR.id(), 2), Item::new_int_int(ItemId::STAFF_OF_WATER.id(), 2), Item::new_int_int(ItemId::STAFF_OF_EARTH.id(), 2), Item::new_int_int(ItemId::STAFF_OF_FIRE.id(), 2)])) } else { Shop::new_6(false, 30000, 100, 55, 2, &arr!([Item::new_int_int(ItemId::STAFF.id(), 5), Item::new_int_int(ItemId::MAGIC_STAFF.id(), 5), Item::new_int_int(ItemId::STAFF_OF_AIR.id(), 2), Item::new_int_int(ItemId::STAFF_OF_WATER.id(), 2), Item::new_int_int(ItemId::STAFF_OF_EARTH.id(), 2), Item::new_int_int(ItemId::STAFF_OF_FIRE.id(), 2)])) });
        }
        return self.f().shop.get();
    }
}
