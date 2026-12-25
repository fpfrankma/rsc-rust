// Translated from com.openrsc.server.plugins.authentic.npcs.edgeville.OziachsRunePlateShop by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub OziachsRunePlateShop(OziachsRunePlateShopFields): AbstractShop, "com.openrsc.server.plugins.authentic.npcs.edgeville.OziachsRunePlateShop" [] {
        shop: Shop,
    }
    methods {
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| OziachsRunePlateShop::of(this).block_talk_npc(player, n);
        ABSTRACT_SHOP_GET_SHOPS: fn(&Obj, &World) -> Array<Shop> = |this, world| OziachsRunePlateShop::of(this).get_shops(world);
        ABSTRACT_SHOP_IS_MEMBERS: fn(&Obj) -> bool = |this| OziachsRunePlateShop::of(this).is_members();
        ABSTRACT_SHOP_GET_SHOP: fn(&Obj) -> Shop = |this| OziachsRunePlateShop::of(this).get_shop();
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| OziachsRunePlateShop::of(this).on_talk_npc(player, n);
    }
}

impl OziachsRunePlateShop {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractShop::init(self);
        self.f().shop.set(Shop::new_6(false, 30000, 100, 60, 2, &arr!([Item::new_int_int(ItemId::RUNE_PLATE_MAIL_BODY.id(), 2)])));
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::OZIACH.id() && player.get_quest_stage(ServerConstantsQuests::DRAGON_SLAYER) == -1;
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
            Functions::say_3(player, n, &arr!([s("I have slain the dragon")])).await;
            Functions::npcsay(player, n, &arr!([s("Well done")])).await;
            let option: i32 = Functions::multi_3(player, n, &arr!([s("Can I buy a rune plate mail body now please?"), s("Thank you")])).await;
            if option == 0 {
                player.set_accessing_shop(&self.f().shop.get());
                ActionSender::show_shop(player, &self.f().shop.get());
            }
        })
    }
}
