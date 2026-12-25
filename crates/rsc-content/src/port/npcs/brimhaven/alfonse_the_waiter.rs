// Translated from com.openrsc.server.plugins.authentic.npcs.brimhaven.AlfonseTheWaiter by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub AlfonseTheWaiter(AlfonseTheWaiterFields): AbstractShop, "com.openrsc.server.plugins.authentic.npcs.brimhaven.AlfonseTheWaiter" [] {
        shop: Shop,
    }
    methods {
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| AlfonseTheWaiter::of(this).on_talk_npc(player, n);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| AlfonseTheWaiter::of(this).block_talk_npc(player, n);
        ABSTRACT_SHOP_GET_SHOPS: fn(&Obj, &World) -> Array<Shop> = |this, world| AlfonseTheWaiter::of(this).get_shops(world);
        ABSTRACT_SHOP_IS_MEMBERS: fn(&Obj) -> bool = |this| AlfonseTheWaiter::of(this).is_members();
        ABSTRACT_SHOP_GET_SHOP: fn(&Obj) -> Shop = |this| AlfonseTheWaiter::of(this).get_shop();
    }
}

impl AlfonseTheWaiter {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractShop::init(self);
        self.f().shop.set(Shop::new_6(false, 10000, 110, 75, 2, &arr!([Item::new_int_int(ItemId::HERRING.id(), 5), Item::new_int_int(ItemId::COD.id(), 5), Item::new_int_int(ItemId::TUNA.id(), 5), Item::new_int_int(ItemId::LOBSTER.id(), 3), Item::new_int_int(ItemId::SWORDFISH.id(), 2)])));
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::ALFONSE_THE_WAITER.id() {
                Functions::npcsay(player, n, &arr!([s("Welcome to the shrimp and parrot"), s("Would you like to order sir?")])).await;
                let mut menu: i32 = 0;
                if ShieldOfArrav::is_black_arm_gang(player) || player.get_quest_stage(ServerConstantsQuests::HEROS_QUEST) != 1 && player.get_quest_stage(ServerConstantsQuests::HEROS_QUEST) != 2 && !player.get_cache().has_key(&s("pheonix_mission")) && !player.get_cache().has_key(&s("pheonix_alf")) {
                    menu = Functions::multi_3(player, n, &arr!([s("Yes please"), s("No thankyou")])).await;
                } else {
                    menu = Functions::multi_3(player, n, &arr!([s("Yes please"), s("No thankyou"), s("Do you sell Gherkins?")])).await;
                }
                if menu == 0 {
                    player.set_accessing_shop(&self.f().shop.get());
                    ActionSender::show_shop(player, &self.f().shop.get());
                } else if menu == 2 {
                    Functions::npcsay(player, n, &arr!([s("Hmm ask Charlie the cook round the back"), s("He may have some Gherkins for you")])).await;
                    Functions::mes(&arr!([s("Alfonse winks")]));
                    Functions::delay_1(3).await;
                    player.get_cache().store(&s("talked_alf"), Some(true));
                    player.get_cache().remove(&s("pheonix_alf"));
                }
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::ALFONSE_THE_WAITER.id();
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
