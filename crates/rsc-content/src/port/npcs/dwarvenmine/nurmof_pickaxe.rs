// Translated from com.openrsc.server.plugins.authentic.npcs.dwarvenmine.NurmofPickaxe by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub NurmofPickaxe(NurmofPickaxeFields): AbstractShop, "com.openrsc.server.plugins.authentic.npcs.dwarvenmine.NurmofPickaxe" [] {
        shop: Shop,
    }
    methods {
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| NurmofPickaxe::of(this).block_talk_npc(player, n);
        ABSTRACT_SHOP_GET_SHOPS: fn(&Obj, &World) -> Array<Shop> = |this, world| NurmofPickaxe::of(this).get_shops(world);
        ABSTRACT_SHOP_IS_MEMBERS: fn(&Obj) -> bool = |this| NurmofPickaxe::of(this).is_members();
        ABSTRACT_SHOP_GET_SHOP: fn(&Obj) -> Shop = |this| NurmofPickaxe::of(this).get_shop();
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| NurmofPickaxe::of(this).on_talk_npc(player, n);
    }
}

impl NurmofPickaxe {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractShop::init(self);
        self.f().shop.set(Shop::new_6(false, 25000, 100, 60, 2, &arr!([Item::new_int_int(ItemId::BRONZE_PICKAXE.id(), 6), Item::new_int_int(ItemId::IRON_PICKAXE.id(), 5), Item::new_int_int(ItemId::STEEL_PICKAXE.id(), 4), Item::new_int_int(ItemId::MITHRIL_PICKAXE.id(), 3), Item::new_int_int(ItemId::ADAMANTITE_PICKAXE.id(), 2), Item::new_int_int(ItemId::RUNE_PICKAXE.id(), 1)])));
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::NURMOF.id();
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
            Functions::npcsay(player, n, &arr!([s("greetings welcome to my pickaxe shop"), s("Do you want to buy my premium quality pickaxes")])).await;
            let options: List<Str> = List::<Str>::new();
            options.add(&s("Yes please"));
            options.add(&s("No thankyou"));
            options.add(&s("Are your pickaxes better than other pickaxes then?"));
            let option: i32 = Functions::multi_4(player, n, false, &options.to_array()).await;
            if option == 0 {
                Functions::say_3(player, n, &arr!([s("Yes please")])).await;
                player.set_accessing_shop(&self.f().shop.get());
                ActionSender::show_shop(player, &self.f().shop.get());
            } else if option == 1 {
                Functions::say_3(player, n, &arr!([s("No thankyou\"")])).await;
            } else if option == 2 {
                Functions::say_3(player, n, &arr!([s("Are your pickaxes better than other pickaxes then?")])).await;
                Functions::npcsay(player, n, &arr!([s("Of course they are"), s("My pickaxes are made of higher grade metal than your ordinary bronze pickaxes"), s("Allowing you to have multiple swings at a rock until you get the ore from it")])).await;
            } else {
            }
        })
    }
}
