// Translated from com.openrsc.server.plugins.authentic.npcs.lostcity.Irksol by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Irksol(IrksolFields): AbstractShop, "com.openrsc.server.plugins.authentic.npcs.lostcity.Irksol" [] {
        shop: Shop,
    }
    methods {
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| Irksol::of(this).on_talk_npc(player, n);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| Irksol::of(this).block_talk_npc(player, n);
        ABSTRACT_SHOP_GET_SHOPS: fn(&Obj, &World) -> Array<Shop> = |this, world| Irksol::of(this).get_shops(world);
        ABSTRACT_SHOP_IS_MEMBERS: fn(&Obj) -> bool = |this| Irksol::of(this).is_members();
        ABSTRACT_SHOP_GET_SHOP: fn(&Obj) -> Shop = |this| Irksol::of(this).get_shop();
    }
}

impl Irksol {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractShop::init(self);
        self.f().shop.set(Shop::new_6(false, 3000, 50, 30, 2, &arr!([Item::new_int_int(ItemId::RUBY_RING.id(), 5)])));
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::IRKSOL.id() {
                Functions::npcsay(player, n, &arr!([s("selling ruby rings"), s("The best deals in all the planes of existance")])).await;
                let option: i32 = Functions::multi_4(player, n, false, &arr!([s("I'm interested in these deals"), s("No thankyou")])).await;
                match option {
                    0 => {
                        Functions::say_3(player, n, &arr!([s("I'm interested in these deals")])).await;
                        Functions::npcsay(player, n, &arr!([s("Take a look at these beauties")])).await;
                        player.set_accessing_shop(&self.f().shop.get());
                        ActionSender::show_shop(player, &self.f().shop.get());
                    }
                    1 => {
                        Functions::say_3(player, n, &arr!([s("no thankyou")])).await;
                    }
                    _ => {}
                }
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::IRKSOL.id();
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
