// Translated from com.openrsc.server.plugins.authentic.npcs.varrock.Valaine by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Valaine(ValaineFields): AbstractShop, "com.openrsc.server.plugins.authentic.npcs.varrock.Valaine" [] {
        vals_shop: Shop,
    }
    methods {
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| Valaine::of(this).block_talk_npc(player, n);
        ABSTRACT_SHOP_GET_SHOPS: fn(&Obj, &World) -> Array<Shop> = |this, world| Valaine::of(this).get_shops(world);
        ABSTRACT_SHOP_IS_MEMBERS: fn(&Obj) -> bool = |this| Valaine::of(this).is_members();
        ABSTRACT_SHOP_GET_SHOP: fn(&Obj) -> Shop = |this| Valaine::of(this).get_shop();
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| Valaine::of(this).on_talk_npc(player, n);
    }
}

impl Valaine {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractShop::init(self);
        self.f().vals_shop.set(Shop::new_6(true, 60000, 130, 40, 3, &arr!([Item::new_int_int(ItemId::BLUE_CAPE.id(), 2), Item::new_int_int(ItemId::LARGE_BLACK_HELMET.id(), 1), Item::new_int_int(ItemId::BLACK_PLATE_MAIL_LEGS.id(), 1), Item::new_int_int(ItemId::ADAMANTITE_PLATE_MAIL_BODY.id(), 1)])));
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::VALAINE.id();
    }
    pub fn get_shops(&self, world: &World) -> Array<Shop> {
        return arr!([self.f().vals_shop.get()]);
    }
    pub fn is_members(&self) -> bool {
        return false;
    }
    pub fn get_shop(&self) -> Shop {
        return self.f().vals_shop.get();
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, n, &arr!([s("Hello there."), s("Want to have a look at what we're selling today?")])).await;
            let opt: i32 = Functions::multi_4(player, n, false, &arr!([s("Yes please"), s("No thank you")])).await;
            if opt == 0 {
                Functions::say_3(player, n, &arr!([s("Yes please.")])).await;
                player.set_accessing_shop(&self.f().vals_shop.get());
                ActionSender::show_shop(player, &self.f().vals_shop.get());
            }
        })
    }
}
