// Translated from com.openrsc.server.plugins.authentic.npcs.gnomevillage.BolkoyGeneralStore by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub BolkoyGeneralStore(BolkoyGeneralStoreFields): AbstractShop, "com.openrsc.server.plugins.authentic.npcs.gnomevillage.BolkoyGeneralStore" [] {
        shop: Shop,
    }
    methods {
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| BolkoyGeneralStore::of(this).on_talk_npc(player, n);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| BolkoyGeneralStore::of(this).block_talk_npc(player, n);
        ABSTRACT_SHOP_GET_SHOPS: fn(&Obj, &World) -> Array<Shop> = |this, world| BolkoyGeneralStore::of(this).get_shops(world);
        ABSTRACT_SHOP_IS_MEMBERS: fn(&Obj) -> bool = |this| BolkoyGeneralStore::of(this).is_members();
        ABSTRACT_SHOP_GET_SHOP: fn(&Obj) -> Shop = |this| BolkoyGeneralStore::of(this).get_shop();
    }
}

impl BolkoyGeneralStore {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractShop::init(self);
        self.f().shop.set(Shop::new_6(true, 15000, 130, 40, 3, &arr!([Item::new_int_int(ItemId::BRONZE_PICKAXE.id(), 5), Item::new_int_int(ItemId::POT.id(), 3), Item::new_int_int(ItemId::JUG.id(), 2), Item::new_int_int(ItemId::SHEARS.id(), 2), Item::new_int_int(ItemId::BUCKET.id(), 2), Item::new_int_int(ItemId::TINDERBOX.id(), 2), Item::new_int_int(ItemId::CHISEL.id(), 2), Item::new_int_int(ItemId::HAMMER.id(), 5), Item::new_int_int(ItemId::BRONZE_ARROWS.id(), 30), Item::new_int_int(ItemId::COOKEDMEAT.id(), 2)])));
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            match player.get_quest_stage(ServerConstantsQuests::TREE_GNOME_VILLAGE) {
                0 | 1 | 2 | 3 | 4 => {
                    Functions::say_3(player, n, &arr!([s("hello there")])).await;
                    Functions::npcsay(player, n, &arr!([s("hello stranger, are you"), s("new to these parts?"), s("i'm bolkoy by the way"), s("i'm the village shop keeper"), s("would you like to buy something?")])).await;
                    self.dialogue_shop(player, n).await;
                }
                5 => {
                    Functions::say_3(player, n, &arr!([s("hello")])).await;
                    Functions::npcsay(player, n, &arr!([s("hello traveller"), s("amazing, you recovered the orb"), s("well i am impressed"), s("would you like to buy something?")])).await;
                    self.dialogue_shop(player, n).await;
                }
                6 => {
                    if !player.get_cache().has_key(&s("looted_orbs_protect")) {
                        Functions::say_3(player, n, &arr!([s("hi")])).await;
                        Functions::npcsay(player, n, &arr!([s("oh, hello there"), s("have you heard? they took"), s("the other orbs, it's terrible"), s("i suppose the show must go on"), s("would you like to buy something?")])).await;
                    } else {
                        Functions::say_3(player, n, &arr!([s("hello")])).await;
                        Functions::npcsay(player, n, &arr!([s("hello there"), s("you're that hero who saved the orbs"), s("soon we will perform the ritual"), s("and the village will be safe again"), s("anyway, would you like anything from my shop?")])).await;
                    }
                    self.dialogue_shop(player, n).await;
                }
                -1 => {
                    Functions::say_3(player, n, &arr!([s("welcome, welcome")])).await;
                    Functions::npcsay(player, n, &arr!([s("it's good to see you again"), s("the village is much safer now"), s("by the way i'm the village shop keeper"), s("would you like to buy something?")])).await;
                    self.dialogue_shop(player, n).await;
                }
                _ => {}
            }
        })
    }
    pub fn dialogue_shop<'a>(&'a self, player: &'a Player, bolkoy: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            let options: i32 = Functions::multi_4(player, bolkoy, false, &arr!([s("What have you got?"), s("No thankyou")])).await;
            if options == 0 {
                Functions::say_3(player, bolkoy, &arr!([s("what have you got?")])).await;
                Functions::npcsay(player, bolkoy, &arr!([s("take a look")])).await;
                player.set_accessing_shop(&self.f().shop.get());
                ActionSender::show_shop(player, &self.f().shop.get());
            } else if options == 1 {
                Functions::say_3(player, bolkoy, &arr!([s("no thankyou")])).await;
                Functions::npcsay(player, bolkoy, &arr!([s("ok maybe later")])).await;
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::BOLKOY.id();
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
