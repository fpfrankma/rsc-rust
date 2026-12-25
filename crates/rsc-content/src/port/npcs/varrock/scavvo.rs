// Translated from com.openrsc.server.plugins.authentic.npcs.varrock.Scavvo by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Scavvo(ScavvoFields): AbstractShop, "com.openrsc.server.plugins.authentic.npcs.varrock.Scavvo" [] {
        scavvos_shop: Shop,
    }
    methods {
        ABSTRACT_SHOP_GET_SHOPS: fn(&Obj, &World) -> Array<Shop> = |this, world| Scavvo::of(this).get_shops(world);
        ABSTRACT_SHOP_IS_MEMBERS: fn(&Obj) -> bool = |this| Scavvo::of(this).is_members();
        ABSTRACT_SHOP_GET_SHOP: fn(&Obj) -> Shop = |this| Scavvo::of(this).get_shop();
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| Scavvo::of(this).on_talk_npc(player, n);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| Scavvo::of(this).block_talk_npc(player, n);
    }
}

impl Scavvo {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractShop::init(self);
        self.f().scavvos_shop.set(null());
    }
    pub fn get_shops(&self, world: &World) -> Array<Shop> {
        return arr!([self.get_shop_1(world)]);
    }
    pub fn is_members(&self) -> bool {
        return false;
    }
    pub fn get_shop(&self) -> Shop {
        return self.f().scavvos_shop.get();
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, n, &arr!([s("Ello matey"), s("Want to buy some exciting new toys?")])).await;
            let options: i32 = Functions::multi_4(player, n, false, &arr!([s("No, toys are for kids"), s("Lets have a look then"), s("Ooh goody goody toys")])).await;
            if options == 0 {
                Functions::say_3(player, n, &arr!([s("No toys are for kids")])).await;
            } else if options == 1 {
                Functions::say_3(player, n, &arr!([s("Let's have a look then")])).await;
            } else if options == 2 {
                Functions::say_3(player, n, &arr!([s("Ooh goody goody toys")])).await;
            }
            if options == 1 || options == 2 {
                player.set_accessing_shop(&self.f().scavvos_shop.get());
                ActionSender::show_shop(player, &self.f().scavvos_shop.get());
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::SCAVVO.id();
    }
    pub fn get_shop_1(&self, world: &World) -> Shop {
        if self.f().scavvos_shop.get().is_null() {
            self.f().scavvos_shop.set(Shop::new_6(false, 300000, 100, 60, 2, &arr!([Item::new_int_int(ItemId::RUNE_SKIRT.id(), 1), Item::new_int_int(ItemId::RUNE_PLATE_MAIL_LEGS.id(), 1), Item::new_int_int(ItemId::RUNE_MACE.id(), 1), Item::new_int_int(ItemId::RUNE_CHAIN_MAIL_BODY.id(), 1), Item::new_int_int(ItemId::RUNE_LONG_SWORD.id(), 1), Item::new_int_int(ItemId::RUNE_SHORT_SWORD.id(), 1)])));
        }
        return self.f().scavvos_shop.get();
    }
}
