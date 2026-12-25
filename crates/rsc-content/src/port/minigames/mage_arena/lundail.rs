// Translated from com.openrsc.server.plugins.authentic.minigames.mage_arena.Lundail by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Lundail(LundailFields): AbstractShop, "com.openrsc.server.plugins.authentic.minigames.mage_arena.Lundail" [] {
        shop: Shop,
    }
    methods {
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| Lundail::of(this).on_talk_npc(player, n);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| Lundail::of(this).block_talk_npc(player, n);
        ABSTRACT_SHOP_GET_SHOPS: fn(&Obj, &World) -> Array<Shop> = |this, word| Lundail::of(this).get_shops(word);
        ABSTRACT_SHOP_IS_MEMBERS: fn(&Obj) -> bool = |this| Lundail::of(this).is_members();
        ABSTRACT_SHOP_GET_SHOP: fn(&Obj) -> Shop = |this| Lundail::of(this).get_shop();
    }
}

impl Lundail {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractShop::init(self);
        self.f().shop.set(Shop::new_6(false, 6000, 190, 60, 10, &arr!([Item::new_int_int(ItemId::AIR_RUNE.id(), 100), Item::new_int_int(ItemId::FIRE_RUNE.id(), 100), Item::new_int_int(ItemId::WATER_RUNE.id(), 100), Item::new_int_int(ItemId::EARTH_RUNE.id(), 100), Item::new_int_int(ItemId::MIND_RUNE.id(), 100), Item::new_int_int(ItemId::BODY_RUNE.id(), 100)])));
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::say_3(player, n, &arr!([s("well hello sir")])).await;
            Functions::npcsay(player, n, &arr!([s("hello brave adventurer"), s("how can i help you?")])).await;
            let option: i32 = Functions::multi_3(player, n, &arr!([s("what are you selling?"), s("what's that big old building behind us?")])).await;
            match option {
                0 => {
                    Functions::npcsay(player, n, &arr!([s("why, i sell rune stones"), s("i've got some good stuff, real powerful little rocks"), s("take a look")])).await;
                    player.set_accessing_shop(&self.f().shop.get());
                    ActionSender::show_shop(player, &self.f().shop.get());
                }
                1 => {
                    Functions::npcsay(player, n, &arr!([s("why that my friend..."), s("...is the mage battle arena"), s("top mages come from all over to compete in the arena"), s("few return back, most get fried...hence the smell")])).await;
                    Functions::npcsay(player, n, &arr!([s("hmmm.. i did notice")])).await;
                }
                _ => {}
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::LUNDAIL.id();
    }
    pub fn get_shops(&self, word: &World) -> Array<Shop> {
        return arr!([self.f().shop.get()]);
    }
    pub fn is_members(&self) -> bool {
        return true;
    }
    pub fn get_shop(&self) -> Shop {
        return self.f().shop.get();
    }
}
