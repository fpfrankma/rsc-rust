// Translated from com.openrsc.server.plugins.authentic.npcs.CraftingEquipmentShops by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub CraftingEquipmentShops(CraftingEquipmentShopsFields): AbstractShop, "com.openrsc.server.plugins.authentic.npcs.CraftingEquipmentShops" [] {
        shop: Shop,
        shops: Array<Shop>,
    }
    methods {
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| CraftingEquipmentShops::of(this).block_talk_npc(player, n);
        ABSTRACT_SHOP_GET_SHOPS: fn(&Obj, &World) -> Array<Shop> = |this, world| CraftingEquipmentShops::of(this).get_shops(world);
        ABSTRACT_SHOP_IS_MEMBERS: fn(&Obj) -> bool = |this| CraftingEquipmentShops::of(this).is_members();
        ABSTRACT_SHOP_GET_SHOP: fn(&Obj) -> Shop = |this| CraftingEquipmentShops::of(this).get_shop();
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| CraftingEquipmentShops::of(this).on_talk_npc(player, n);
        OP_NPC_TRIGGER_ON_OP_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc, &'b Str) -> Later<'b, ()> = |this, player, n, command| CraftingEquipmentShops::of(this).on_op_npc(player, n, command);
    }
}

impl CraftingEquipmentShops {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractShop::init(self);
        self.f().shop.set(null());
        self.f().shops.set(null());
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::ROMMIK.id() || n.get_id() == NpcId::DOMMIK.id();
    }
    pub fn get_shops(&self, world: &World) -> Array<Shop> {
        if self.f().shops.get().is_null() {
            self.f().shops.set(Array::<Shop>::new(2));
            self.f().shops.get().set(0, Shop::new(&self.get_shop_1(world), &s("Al_Kharid"), &arr!([NpcId::DOMMIK.id()])));
            self.f().shops.get().set(1, Shop::new(&self.get_shop_1(world), &s("Rimmington"), &arr!([NpcId::ROMMIK.id()])));
        }
        return self.f().shops.get();
    }
    pub fn is_members(&self) -> bool {
        return false;
    }
    pub fn get_shop(&self) -> Shop {
        throw(Throwable::new("RuntimeException", &s("Method not used.").obj().text()));
        unreachable!()
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            let shop: Shop = self.get_shop_2(n, player);
            if !shop.is_null() {
                Functions::npcsay(player, n, &arr!([s("Would you like to buy some crafting equipment")])).await;
                let option: i32 = Functions::multi_3(player, n, &arr!([s("No I've got all the crafting equipment I need"), s("Let's see what you've got then")])).await;
                if option == 0 {
                    Functions::npcsay(player, n, &arr!([s("Ok fair well on your travels")])).await;
                } else if option == 1 {
                    player.set_accessing_shop(&shop);
                    ActionSender::show_shop(player, &shop);
                }
            }
        })
    }
    pub fn on_op_npc<'a>(&'a self, player: &'a Player, n: &'a Npc, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            let store_owner: Npc = player.get_world().get_npc_5(n.get_id(), player.get_x() - 2, player.get_x() + 2, player.get_y() - 2, player.get_y() + 2);
            if store_owner.is_null() {
                return;
            }
            let shop: Shop = self.get_shop_2(n, player);
        })
    }
    pub fn get_shop_2(&self, n: &Npc, player: &Player) -> Shop {
        let mut accessed_shop: Shop = null();
        let location: Point = player.get_location();
        for current_shop in self.f().shops.get().each() {
            if !current_shop.is_null() {
                for i in current_shop.f().owner_i_ds.get().each() {
                    if i == n.get_id() {
                        accessed_shop = current_shop.clone();
                    }
                }
            }
        }
        return accessed_shop.clone();
    }
    pub fn get_shop_1(&self, world: &World) -> Shop {
        if self.f().shop.get().is_null() {
            let shop_items: List<Item> = List::<Item>::new();
            Collections::add_all(&shop_items, &arr!([Item::new_int_int(ItemId::CHISEL.id(), 2), Item::new_int_int(ItemId::RING_MOULD.id(), 4), Item::new_int_int(ItemId::NECKLACE_MOULD.id(), 2), Item::new_int_int(ItemId::AMULET_MOULD.id(), 2)]));
            Collections::add_all(&shop_items, &arr!([Item::new_int_int(ItemId::NEEDLE.id(), 3), Item::new_int_int(ItemId::THREAD.id(), 100)]));
            Collections::add_all(&shop_items, &arr!([Item::new_int_int(ItemId::HOLY_SYMBOL_MOULD.id(), 3)]));
            let final_items: Array<Item> = Array::<Item>::new(shop_items.size());
            self.f().shop.set(Shop::new_6(false, 5000, 100, 65, 2, &shop_items.to_array_in(&final_items)));
        }
        return self.f().shop.get();
    }
}
