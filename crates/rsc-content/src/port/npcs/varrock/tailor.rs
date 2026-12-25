// Translated from com.openrsc.server.plugins.authentic.npcs.varrock.Tailor by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Tailor(TailorFields): AbstractShop, "com.openrsc.server.plugins.authentic.npcs.varrock.Tailor" [] {
        shop: Shop,
    }
    methods {
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| Tailor::of(this).block_talk_npc(player, n);
        ABSTRACT_SHOP_GET_SHOPS: fn(&Obj, &World) -> Array<Shop> = |this, world| Tailor::of(this).get_shops(world);
        ABSTRACT_SHOP_IS_MEMBERS: fn(&Obj) -> bool = |this| Tailor::of(this).is_members();
        ABSTRACT_SHOP_GET_SHOP: fn(&Obj) -> Shop = |this| Tailor::of(this).get_shop();
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| Tailor::of(this).on_talk_npc(player, n);
    }
}

impl Tailor {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractShop::init(self);
        self.f().shop.set(Shop::new_6(false, 30000, 130, 40, 2, &arr!([Item::new_int_int(ItemId::CHEFS_HAT.id(), 0), Item::new_int_int(ItemId::BLUE_WIZARDSHAT.id(), 3), Item::new_int_int(ItemId::YELLOW_CAPE.id(), 1), Item::new_int_int(ItemId::GREY_WOLF_FUR.id(), 3), Item::new_int_int(ItemId::FUR.id(), 3), Item::new_int_int(ItemId::NEEDLE.id(), 3), Item::new_int_int(ItemId::THREAD.id(), 100), Item::new_int_int(ItemId::LEATHER_GLOVES.id(), 10), Item::new_int_int(ItemId::BOOTS.id(), 10), Item::new_int_int(ItemId::PRIEST_ROBE.id(), 3), Item::new_int_int(ItemId::PRIEST_GOWN.id(), 3), Item::new_int_int(ItemId::BROWN_APRON.id(), 1), Item::new_int_int(ItemId::PINK_SKIRT.id(), 5), Item::new_int_int(ItemId::BLACK_SKIRT.id(), 3), Item::new_int_int(ItemId::BLUE_SKIRT.id(), 2), Item::new_int_int(ItemId::RED_CAPE.id(), 4), Item::new_int_int(ItemId::EYE_PATCH.id(), 3)])));
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::TAILOR.id();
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
            Functions::npcsay(player, n, &arr!([s("Now you look like someone who goes to a lot of fancy dress parties")])).await;
            Functions::say_3(player, n, &arr!([s("Errr... what are you saying exactly?")])).await;
            Functions::npcsay(player, n, &arr!([s("I'm just saying that perhaps you would like to peruse my selection of garments")])).await;
            let opt: i32 = Functions::multi_4(player, n, false, &arr!([s("I think I might just leave the perusing for now thanks"), s("OK,lets see what you've got then")])).await;
            if opt == 0 {
                Functions::say_3(player, n, &arr!([s("I think I might just leave the perusing for now thanks")])).await;
            } else if opt == 1 {
                Functions::say_3(player, n, &arr!([s("OK,let's see what you've got then")])).await;
                player.set_accessing_shop(&self.f().shop.get());
                ActionSender::show_shop(player, &self.f().shop.get());
            }
        })
    }
}
