// Translated from com.openrsc.server.plugins.authentic.npcs.alkharid.LouieLegs by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub LouieLegs(LouieLegsFields): AbstractShop, "com.openrsc.server.plugins.authentic.npcs.alkharid.LouieLegs" [] {
        shop: Shop,
    }
    methods {
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| LouieLegs::of(this).block_talk_npc(player, n);
        ABSTRACT_SHOP_GET_SHOPS: fn(&Obj, &World) -> Array<Shop> = |this, world| LouieLegs::of(this).get_shops(world);
        ABSTRACT_SHOP_IS_MEMBERS: fn(&Obj) -> bool = |this| LouieLegs::of(this).is_members();
        ABSTRACT_SHOP_GET_SHOP: fn(&Obj) -> Shop = |this| LouieLegs::of(this).get_shop();
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| LouieLegs::of(this).on_talk_npc(player, n);
    }
}

impl LouieLegs {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractShop::init(self);
        self.f().shop.set(null());
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::LOUIE_LEGS.id();
    }
    pub fn get_shops(&self, world: &World) -> Array<Shop> {
        return arr!([self.get_shop_1(world)]);
    }
    pub fn is_members(&self) -> bool {
        return false;
    }
    pub fn get_shop(&self) -> Shop {
        return self.f().shop.get();
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            let mut options: Array<Str> = null();
            Functions::npcsay(player, n, &arr!([s("Hey, wanna buy some armour?")])).await;
            if player.get_quest_stage(ServerConstantsQuests::FAMILY_CREST) <= 2 || player.get_quest_stage(ServerConstantsQuests::FAMILY_CREST) >= 5 {
                options = arr!([s("What have you got?"), s("No, thank you")]);
            } else {
                options = arr!([s("What have you got?"), s("No, thank you"), s("I'm in search of a man named adam fitzharmon")]);
            }
            let option: i32 = Functions::multi_3(player, n, &options).await;
            if option == 0 {
                Functions::npcsay(player, n, &arr!([s("Take a look, see")])).await;
                player.set_accessing_shop(&self.get_shop_1(&player.get_world()));
                ActionSender::show_shop(player, &self.get_shop_1(&player.get_world()));
            } else if option == 1 {
            } else if option == 2 {
                Functions::npcsay(player, n, &arr!([s("I haven't seen him"), s("I'm sure if he's been to Al Kharid recently"), s("Someone around here will have seen him though")])).await;
            }
        })
    }
    pub fn get_shop_1(&self, world: &World) -> Shop {
        if self.f().shop.get().is_null() {
            self.f().shop.set(Shop::new_6(false, 25000, 100, 65, 1, &arr!([Item::new_int_int(ItemId::BRONZE_PLATE_MAIL_LEGS.id(), 5), Item::new_int_int(ItemId::IRON_PLATE_MAIL_LEGS.id(), 3), Item::new_int_int(ItemId::STEEL_PLATE_MAIL_LEGS.id(), 2), Item::new_int_int(ItemId::BLACK_PLATE_MAIL_LEGS.id(), 1), Item::new_int_int(ItemId::MITHRIL_PLATE_MAIL_LEGS.id(), 1), Item::new_int_int(ItemId::ADAMANTITE_PLATE_MAIL_LEGS.id(), 1)])));
        }
        return self.f().shop.get();
    }
}
