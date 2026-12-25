// Translated from com.openrsc.server.plugins.authentic.quests.members.legendsquest.npcs.shop.SiegfriedErkel by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub SiegfriedErkel(SiegfriedErkelFields): AbstractShop, "com.openrsc.server.plugins.authentic.quests.members.legendsquest.npcs.shop.SiegfriedErkel" [] {
        shop: Shop,
    }
    methods {
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| SiegfriedErkel::of(this).on_talk_npc(player, n);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| SiegfriedErkel::of(this).block_talk_npc(player, n);
        ABSTRACT_SHOP_GET_SHOPS: fn(&Obj, &World) -> Array<Shop> = |this, world| SiegfriedErkel::of(this).get_shops(world);
        ABSTRACT_SHOP_IS_MEMBERS: fn(&Obj) -> bool = |this| SiegfriedErkel::of(this).is_members();
        ABSTRACT_SHOP_GET_SHOP: fn(&Obj) -> Shop = |this| SiegfriedErkel::of(this).get_shop();
    }
}

impl SiegfriedErkel {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractShop::init(self);
        self.f().shop.set(Shop::new_6(false, 60000, 150, 50, 2, &arr!([Item::new_int_int(ItemId::MITHRIL_SEED.id(), 6), Item::new_int_int(ItemId::DUSTY_KEY.id(), 5), Item::new_int_int(ItemId::SILVERLIGHT.id(), 4), Item::new_int_int(ItemId::MAZE_KEY.id(), 3), Item::new_int_int(ItemId::RIGHT_HALF_DRAGON_SQUARE_SHIELD.id(), 1), Item::new_int_int(ItemId::CAPE_OF_LEGENDS.id(), 3)])));
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if player.get_quest_stage(ServerConstantsQuests::LEGENDS_QUEST) != -1 {
                Functions::npcsay(player, n, &arr!([s("I'm sorry but the services of this shop are only for "), s("the pleasure of those who are rightfull members of the "), s("Legends Guild. I would get into serious trouble if I sold "), s("a non-member an item from this store.")])).await;
            } else {
                Functions::npcsay(player, n, &arr!([s("Hello there and welcome to the shop of useful items."), s("Can I help you at all?")])).await;
                let option: i32 = Functions::multi_3(player, n, &arr!([s("Yes please. What are you selling?"), s("No thanks")])).await;
                if option == 0 {
                    Functions::npcsay(player, n, &arr!([s("Take a look")])).await;
                    player.set_accessing_shop(&self.f().shop.get());
                    ActionSender::show_shop(player, &self.f().shop.get());
                } else if option == 1 {
                    Functions::npcsay(player, n, &arr!([s("Ok, well, if you change your mind, do pop back.")])).await;
                }
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::SIEGFRIED_ERKLE.id();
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
