// Translated from com.openrsc.server.plugins.authentic.npcs.alkharid.GemTrader by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub GemTrader(GemTraderFields): AbstractShop, "com.openrsc.server.plugins.authentic.npcs.alkharid.GemTrader" [] {
        shop: Shop,
    }
    methods {
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| GemTrader::of(this).block_talk_npc(player, n);
        ABSTRACT_SHOP_GET_SHOPS: fn(&Obj, &World) -> Array<Shop> = |this, world| GemTrader::of(this).get_shops(world);
        ABSTRACT_SHOP_IS_MEMBERS: fn(&Obj) -> bool = |this| GemTrader::of(this).is_members();
        ABSTRACT_SHOP_GET_SHOP: fn(&Obj) -> Shop = |this| GemTrader::of(this).get_shop();
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| GemTrader::of(this).on_talk_npc(player, n);
    }
}

impl GemTrader {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractShop::init(self);
        self.f().shop.set(Shop::new_6(false, 60000 * 10, 100, 70, 3, &arr!([Item::new_int_int(ItemId::UNCUT_SAPPHIRE.id(), 1), Item::new_int_int(ItemId::UNCUT_EMERALD.id(), 1), Item::new_int_int(ItemId::UNCUT_RUBY.id(), 0), Item::new_int_int(ItemId::UNCUT_DIAMOND.id(), 0), Item::new_int_int(ItemId::SAPPHIRE.id(), 1), Item::new_int_int(ItemId::EMERALD.id(), 1), Item::new_int_int(ItemId::RUBY.id(), 0), Item::new_int_int(ItemId::DIAMOND.id(), 0)])));
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::GEM_TRADER.id();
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
            if n.get_id() == NpcId::GEM_TRADER.id() {
                Functions::npcsay(player, n, &arr!([player.get_text(&s("GemTraderGoodDayToYou")), s("Would you be interested in buying some gems?")])).await;
                let mut options: Array<Str> = null();
                if player.get_quest_stage(ServerConstantsQuests::FAMILY_CREST) <= 2 || player.get_quest_stage(ServerConstantsQuests::FAMILY_CREST) >= 5 {
                    options = arr!([s("Yes please"), s("No thankyou")]);
                } else {
                    options = arr!([s("Yes please"), s("No thankyou"), s("I'm in search of a man named adam fitzharmon")]);
                }
                let option: i32 = Functions::multi_4(player, n, false, &options).await;
                if option == 0 {
                    Functions::say_3(player, n, &arr!([s("Yes please")])).await;
                    player.set_accessing_shop(&self.f().shop.get());
                    ActionSender::show_shop(player, &self.f().shop.get());
                } else if option == 1 {
                    Functions::say_3(player, n, &arr!([s("No thankyou")])).await;
                } else if option == 2 {
                    Functions::say_3(player, n, &arr!([s("I'm in search of a man named Adam Fitzharmon")])).await;
                    Functions::npcsay(player, n, &arr!([s("Fitzharmon eh?"), s("Thats the name of a Varrocian noble family if I'm not mistaken"), s("I have seen a man of that persuasion about the place as of late"), s("Wearing a poncey yellow cape"), s("Came to my store, said he was after jewelry made from the perfect gold"), s("Whatever that means"), s("He's round about the desert still, looking for the perfect gold"), s("He'll be somewhere where he might get some gold I'd wager"), s("He might even be desperate enough to brave the scorpions")])).await;
                    player.update_quest_stage(ServerConstantsQuests::FAMILY_CREST, 4);
                }
            }
        })
    }
}
