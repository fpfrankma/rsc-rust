// Translated from com.openrsc.server.plugins.authentic.npcs.catherby.CandleMakerShop by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub CandleMakerShop(CandleMakerShopFields): AbstractShop, "com.openrsc.server.plugins.authentic.npcs.catherby.CandleMakerShop" [] {
        shop: Shop,
    }
    methods {
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, npc| CandleMakerShop::of(this).block_talk_npc(player, npc);
        ABSTRACT_SHOP_GET_SHOPS: fn(&Obj, &World) -> Array<Shop> = |this, world| CandleMakerShop::of(this).get_shops(world);
        ABSTRACT_SHOP_IS_MEMBERS: fn(&Obj) -> bool = |this| CandleMakerShop::of(this).is_members();
        ABSTRACT_SHOP_GET_SHOP: fn(&Obj) -> Shop = |this| CandleMakerShop::of(this).get_shop();
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, npc| CandleMakerShop::of(this).on_talk_npc(player, npc);
    }
}

impl CandleMakerShop {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractShop::init(self);
        self.f().shop.set(Shop::new_6(false, 1000, 100, 80, 2, &arr!([Item::new_int_int(ItemId::UNLIT_CANDLE.id(), 10)])));
    }
    pub fn block_talk_npc(&self, player: &Player, npc: &Npc) -> bool {
        return npc.get_id() == NpcId::CANDLEMAKER.id();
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
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, npc: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if player.get_cache().has_key(&s("candlemaker")) {
                RuneScript::npcsay(&arr!([s("Have you got any wax yet?")])).await;
                if player.get_carried_items().has_catalog_id(ItemId::WAX_BUCKET.id()) {
                    RuneScript::say(&arr!([s("Yes I have some now")])).await;
                    player.get_carried_items().remove(&Item::new(ItemId::WAX_BUCKET.id()));
                    player.message(&s("You exchange the wax with the candle maker for a black candle"));
                    RuneScript::give(ItemId::UNLIT_BLACK_CANDLE.id(), 1);
                    player.get_cache().remove(&s("candlemaker"));
                } else {
                }
                return;
            }
            let options: List<Str> = List::<Str>::new();
            RuneScript::npcsay(&arr!([s("Hi would you be interested in some of my fine candles")])).await;
            let quest_option: Str = s("Have you got any black candles?");
            if player.get_quest_stage(ServerConstantsQuests::MERLINS_CRYSTAL) == 3 {
                options.add(&quest_option);
            }
            let option_yes: Str = s("Yes please");
            options.add(&option_yes);
            options.add(&s("No thankyou"));
            let option_cape: Str = s("No but I am interested in your cape");
            let final_options: Array<Str> = Array::<Str>::new(options.size());
            let option: i32 = RuneScript::multi(&options.to_array_in(&final_options)).await;
            if option == -1 {
                return;
            }
            if options.get(option).equals_ignore_case(&quest_option) {
                RuneScript::npcsay(&arr!([s("Black candles hmm?"), s("It's very bad luck to make black candles")])).await;
                RuneScript::say(&arr!([s("I can pay well for one")])).await;
                RuneScript::npcsay(&arr!([s("I still dunno"), s("Tell you what, I'll supply with you with a black candle"), s("If you can bring me a bucket full of wax")])).await;
                player.get_cache().store(&s("candlemaker"), Some(true));
            } else if options.get(option).equals_ignore_case(&option_yes) {
                player.set_accessing_shop(&self.f().shop.get());
                ActionSender::show_shop(player, &self.f().shop.get());
            } else {
            }
        })
    }
}
