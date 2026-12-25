// Translated from com.openrsc.server.plugins.authentic.npcs.portsarim.GerrantsFishingGear by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub GerrantsFishingGear(GerrantsFishingGearFields): AbstractShop, "com.openrsc.server.plugins.authentic.npcs.portsarim.GerrantsFishingGear" [] {
        shop: Shop,
    }
    methods {
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| GerrantsFishingGear::of(this).block_talk_npc(player, n);
        ABSTRACT_SHOP_GET_SHOPS: fn(&Obj, &World) -> Array<Shop> = |this, world| GerrantsFishingGear::of(this).get_shops(world);
        ABSTRACT_SHOP_IS_MEMBERS: fn(&Obj) -> bool = |this| GerrantsFishingGear::of(this).is_members();
        ABSTRACT_SHOP_GET_SHOP: fn(&Obj) -> Shop = |this| GerrantsFishingGear::of(this).get_shop();
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| GerrantsFishingGear::of(this).on_talk_npc(player, n);
    }
}

impl GerrantsFishingGear {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractShop::init(self);
        self.f().shop.set(Shop::new_6(false, 12000, 100, 70, 3, &arr!([Item::new_int_int(ItemId::NET.id(), 5), Item::new_int_int(ItemId::FISHING_ROD.id(), 5), Item::new_int_int(ItemId::FLY_FISHING_ROD.id(), 5), Item::new_int_int(ItemId::HARPOON.id(), 2), Item::new_int_int(ItemId::LOBSTER_POT.id(), 2), Item::new_int_int(ItemId::FISHING_BAIT.id(), 200), Item::new_int_int(ItemId::FEATHER.id(), 200), Item::new_int_int(ItemId::RAW_SHRIMP.id(), 0), Item::new_int_int(ItemId::RAW_SARDINE.id(), 0), Item::new_int_int(ItemId::RAW_HERRING.id(), 0), Item::new_int_int(ItemId::RAW_ANCHOVIES.id(), 0), Item::new_int_int(ItemId::RAW_TROUT.id(), 0), Item::new_int_int(ItemId::RAW_PIKE.id(), 0), Item::new_int_int(ItemId::RAW_SALMON.id(), 0), Item::new_int_int(ItemId::RAW_TUNA.id(), 0), Item::new_int_int(ItemId::RAW_LOBSTER.id(), 0), Item::new_int_int(ItemId::RAW_SWORDFISH.id(), 0)])));
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::GERRANT.id();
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
            Functions::npcsay(player, n, &arr!([s("Welcome you can buy any fishing equipment at my store"), s("We'll also buy anything you catch off you")])).await;
            let mut options: Array<Str> = null();
            if player.get_quest_stage(ServerConstantsQuests::HEROS_QUEST) >= 1 && player.get_world().get_server().get_config().f().member_world.get() {
                options = arr!([s("Let's see what you've got then"), s("Sorry, I'm not interested"), s("I want to find out how to catch a lava eel")]);
            } else {
                options = arr!([s("Let's see what you've got then"), s("Sorry, I'm not interested")]);
            }
            let option: i32 = Functions::multi_4(player, n, false, &options).await;
            if option == 0 {
                Functions::say_3(player, n, &arr!([s("Let's see what you've got then")])).await;
                player.set_accessing_shop(&self.f().shop.get());
                ActionSender::show_shop(player, &self.f().shop.get());
            } else if option == 1 {
                Functions::say_3(player, n, &arr!([s("Sorry,I'm not interested")])).await;
            } else if option == 2 {
                Functions::say_3(player, n, &arr!([s("I want to find out how to catch a lava eel")])).await;
                Functions::npcsay(player, n, &arr!([s("Lava eels eh?"), s("That's a tricky one that is"), s("I wouldn't even know where find them myself"), s("Probably in some lava somewhere"), s("You'll also need a lava proof fishing line"), s("The method for this would be take an ordinary fishing rod"), s("And cover it with fire proof blamish oil")])).await;
                if !player.get_carried_items().has_catalog_id_2(ItemId::BLAMISH_SNAIL_SLIME.id(), &Optional::<Option<bool>>::empty()) && !player.get_carried_items().has_catalog_id_2(ItemId::BLAMISH_OIL.id(), &Optional::<Option<bool>>::empty()) && !player.get_carried_items().has_catalog_id_2(ItemId::OILY_FISHING_ROD.id(), &Optional::<Option<bool>>::empty()) {
                    Functions::npcsay(player, n, &arr!([s("Now I may have a jar of Blamish snail slime"), s("I wonder where I put it")])).await;
                    player.message(&s("Gerrant searches about a bit"));
                    Functions::npcsay(player, n, &arr!([s("Aha here it is")])).await;
                    player.message(&s("Gerrant passes you a small jar"));
                    Functions::give(player, ItemId::BLAMISH_SNAIL_SLIME.id(), 1);
                    Functions::npcsay(player, n, &arr!([s("You'll need to mix this with some of the Harralander herb and water")])).await;
                }
            }
        })
    }
}
