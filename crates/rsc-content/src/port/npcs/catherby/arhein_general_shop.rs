// Translated from com.openrsc.server.plugins.authentic.npcs.catherby.ArheinGeneralShop by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub ArheinGeneralShop(ArheinGeneralShopFields): AbstractShop, "com.openrsc.server.plugins.authentic.npcs.catherby.ArheinGeneralShop" [] {
        shop: Shop,
    }
    methods {
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| ArheinGeneralShop::of(this).block_talk_npc(player, n);
        ABSTRACT_SHOP_GET_SHOPS: fn(&Obj, &World) -> Array<Shop> = |this, world| ArheinGeneralShop::of(this).get_shops(world);
        ABSTRACT_SHOP_IS_MEMBERS: fn(&Obj) -> bool = |this| ArheinGeneralShop::of(this).is_members();
        ABSTRACT_SHOP_GET_SHOP: fn(&Obj) -> Shop = |this| ArheinGeneralShop::of(this).get_shop();
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| ArheinGeneralShop::of(this).on_talk_npc(player, n);
    }
}

impl ArheinGeneralShop {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractShop::init(self);
        self.f().shop.set(Shop::new_6(true, 15000, 130, 40, 3, &arr!([Item::new_int_int(ItemId::BUCKET.id(), 10), Item::new_int_int(ItemId::BRONZE_PICKAXE.id(), 2), Item::new_int_int(ItemId::BOWL.id(), 2), Item::new_int_int(ItemId::CAKE_TIN.id(), 2), Item::new_int_int(ItemId::TINDERBOX.id(), 2), Item::new_int_int(ItemId::CHISEL.id(), 2), Item::new_int_int(ItemId::HAMMER.id(), 5), Item::new_int_int(ItemId::ROPE.id(), 2), Item::new_int_int(ItemId::POT.id(), 2)])));
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::ARHEIN.id();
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
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, n, &arr!([s("Hello would you like to trade")])).await;
            let mut option: i32 = Functions::multi_3(player, n, &arr!([s("Yes ok"), s("No thankyou"), s("Is that your ship?")])).await;
            if option == 0 {
                player.set_accessing_shop(&self.f().shop.get());
                ActionSender::show_shop(player, &self.f().shop.get());
            } else if option == 2 {
                Functions::npcsay(player, n, &arr!([s("Yes I use it to make deliver my goods up and down the coast"), s("These crates here are all ready for my next trip")])).await;
                let mut menu_options: Array<Str> = arr!([s("Where do you deliver too?"), s("Are you rich then?")]);
                if player.get_quest_stage(ServerConstantsQuests::MERLINS_CRYSTAL) == 2 {
                    menu_options = arr!([s("Do you deliver to the fort just down the coast?"), s("Where do you deliver too?"), s("Are you rich then?")]);
                    option = Functions::multi_4(player, n, false, &menu_options).await;
                    self.ship_branch_dialogue(player, n, option).await;
                } else {
                    option = Functions::multi_4(player, n, false, &menu_options).await;
                    if option >= 0 {
                        self.ship_branch_dialogue(player, n, option + 1).await;
                    }
                }
            }
        })
    }
    pub fn ship_branch_dialogue<'a>(&'a self, player: &'a Player, n: &'a Npc, option: i32) -> Later<'a, ()> {
        Box::pin(async move {
            let mut option = option;
            if option == 0 {
                Functions::say_3(player, n, &arr!([s("Do you deliver to the fort just down the coast?")])).await;
                Functions::npcsay(player, n, &arr!([s("Yes I do have orders to deliver there from time to time"), s("I think I may have some bits and pieces for them"), s("when I leave here next actually")])).await;
                option = Functions::multi_4(player, n, false, &arr!([s("Can you drop me off on the way down please"), s("Aren't you worried about supplying evil knights?")])).await;
                if option == 0 {
                    Functions::say_3(player, n, &arr!([s("can you drop me off on the way down please")])).await;
                    Functions::npcsay(player, n, &arr!([s("I don't think Sir Mordred would like that"), s("He wants as few outsiders visiting as possible"), s("I wouldn't want to lose his buisness")])).await;
                } else if option == 1 {
                    Functions::say_3(player, n, &arr!([s("Aren't you worried about supplying evil knights")])).await;
                    Functions::npcsay(player, n, &arr!([s("Hey you gotta take business where you can find it these days"), s("Besides if I didn't supply them, someone else would")])).await;
                }
            } else if option == 1 {
                Functions::say_3(player, n, &arr!([s("Where do you deliver to?")])).await;
                Functions::npcsay(player, n, &arr!([s("Oh various places up and down the coast"), s("Mostly Karamja and Port Sarim")])).await;
                option = Functions::multi_4(player, n, false, &arr!([s("I don't suppose I could get a lift anywhere?"), s("Well good luck with your buisness")])).await;
                if option == 0 {
                    Functions::say_3(player, n, &arr!([s("I don't suppose I could get a lift anywhere?")])).await;
                    Functions::npcsay(player, n, &arr!([s("I'm not quite ready to sail yet")])).await;
                } else if option == 1 {
                    Functions::say_3(player, n, &arr!([s("Well good luck with your business")])).await;
                }
            } else if option == 2 {
                Functions::say_3(player, n, &arr!([s("Are you rich then?")])).await;
                Functions::npcsay(player, n, &arr!([s("Business is going reasonably well"), s("I wouldn't say I was the richest of merchants ever"), s("But I'm doing reasonably well")])).await;
            }
        })
    }
}
