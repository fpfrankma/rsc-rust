// Translated from com.openrsc.server.plugins.authentic.npcs.GeneralStore by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub GeneralStore(GeneralStoreFields): AbstractShop, "com.openrsc.server.plugins.authentic.npcs.GeneralStore" [] {
        shop_items: Array<Item>,
        dwarven_shop: Shop,
        shops: Array<Shop>,
    }
    methods {
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| GeneralStore::of(this).block_talk_npc(player, n);
        ABSTRACT_SHOP_GET_SHOPS: fn(&Obj, &World) -> Array<Shop> = |this, world| GeneralStore::of(this).get_shops(world);
        ABSTRACT_SHOP_IS_MEMBERS: fn(&Obj) -> bool = |this| GeneralStore::of(this).is_members();
        ABSTRACT_SHOP_GET_SHOP: fn(&Obj) -> Shop = |this| GeneralStore::of(this).get_shop();
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| GeneralStore::of(this).on_talk_npc(player, n);
        OP_NPC_TRIGGER_ON_OP_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc, &'b Str) -> Later<'b, ()> = |this, player, n, command| GeneralStore::of(this).on_op_npc(player, n, command);
    }
}

impl GeneralStore {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractShop::init(self);
        self.f().shop_items.set(arr!([Item::new_int_int(ItemId::POT.id(), 3), Item::new_int_int(ItemId::JUG.id(), 2), Item::new_int_int(ItemId::SHEARS.id(), 2), Item::new_int_int(ItemId::BUCKET.id(), 2), Item::new_int_int(ItemId::TINDERBOX.id(), 2), Item::new_int_int(ItemId::CHISEL.id(), 2), Item::new_int_int(ItemId::HAMMER.id(), 5), Item::new_int_int(ItemId::SLEEPING_BAG.id(), 10)]));
        self.f().dwarven_shop.set(Shop::new_6(true, 12400, 130, 40, 3, &Arrays::copy_of_range(&self.f().shop_items.get(), 0, 7)));
        self.f().shops.set(null());
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        for s_ in self.f().shops.get().each() {
            if !s_.is_null() {
                for i in s_.f().owner_i_ds.get().each() {
                    if i == n.get_id() {
                        return true;
                    }
                }
            }
        }
        return false;
    }
    pub fn get_shops(&self, world: &World) -> Array<Shop> {
        if self.f().shops.get().is_null() {
            self.f().shops.set(Array::<Shop>::new(9));
            let to_index: i32 = 8;
            let gen_shop: Shop = Shop::new_6(true, 12400, 130, 40, 3, &Arrays::copy_of_range(&self.f().shop_items.get(), 0, to_index));
            self.f().shops.get().set(0, Shop::new(&self.f().dwarven_shop.get(), &s("Dwarven Mine"), &arr!([NpcId::DWARVEN_SHOPKEEPER.id()])));
            self.f().shops.get().set(1, Shop::new(&gen_shop, &s("Varrock"), &arr!([NpcId::SHOPKEEPER_VARROCK.id(), NpcId::SHOP_ASSISTANT_VARROCK.id()])));
            self.f().shops.get().set(2, Shop::new(&gen_shop, &s("Falador"), &arr!([NpcId::SHOPKEEPER_FALADOR.id(), NpcId::SHOP_ASSISTANT_FALADOR.id()])));
            self.f().shops.get().set(3, Shop::new(&gen_shop, &s("Lumbridge"), &arr!([NpcId::SHOPKEEPER_LUMBRIDGE.id(), NpcId::SHOP_ASSISTANT_LUMBRIDGE.id()])));
            self.f().shops.get().set(4, Shop::new(&gen_shop, &s("Rimmington"), &arr!([NpcId::SHOPKEEPER_RIMMINGTON.id(), NpcId::SHOP_ASSISTANT_RIMMINGTON.id()])));
            self.f().shops.get().set(5, Shop::new(&gen_shop, &s("Karamja"), &arr!([NpcId::SHOPKEEPER_KARAMJA.id(), NpcId::SHOP_ASSISTANT_KARAMJA.id()])));
            self.f().shops.get().set(6, Shop::new(&gen_shop, &s("Al_Kharid"), &arr!([NpcId::SHOPKEEPER_ALKHARID.id(), NpcId::SHOP_ASSISTANT_ALKHARID.id()])));
            self.f().shops.get().set(7, Shop::new(&gen_shop, &s("Edgeville"), &arr!([NpcId::SHOPKEEPER_EDGEVILLE.id(), NpcId::SHOP_ASSISTANT_EDGEVILLE.id()])));
            self.f().shops.get().set(8, Shop::new(&gen_shop, &s("Lostcity"), &arr!([NpcId::FAIRY_SHOPKEEPER.id(), NpcId::FAIRY_SHOP_ASSISTANT.id()])));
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
                Functions::npcsay(player, n, &arr!([s("Can I help you at all?")])).await;
                let menu: i32 = Functions::multi_3(player, n, &arr!([s("Yes please, what are you selling?"), s("No thanks")])).await;
                if menu == 0 {
                    Functions::npcsay(player, n, &arr!([s("Take a look")])).await;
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
        if location.get_x() >= 132 && location.get_x() <= 137 && location.get_y() >= 639 && location.get_y() <= 644 {
            accessed_shop = self.f().shops.get().at(3);
        } else if location.get_x() >= 317 && location.get_x() <= 322 && location.get_y() >= 530 && location.get_y() <= 536 {
            accessed_shop = self.f().shops.get().at(2);
        } else if location.get_x() >= 124 && location.get_x() <= 129 && location.get_y() >= 513 && location.get_y() <= 518 {
            accessed_shop = self.f().shops.get().at(1);
        } else {
            for current_shop in self.f().shops.get().each() {
                if !current_shop.is_null() {
                    for i in current_shop.f().owner_i_ds.get().each() {
                        if i == n.get_id() {
                            accessed_shop = current_shop.clone();
                        }
                    }
                }
            }
        }
        return accessed_shop.clone();
    }
}
