// Translated from com.openrsc.server.plugins.authentic.npcs.shilo.Obli by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Obli(ObliFields): AbstractShop, "com.openrsc.server.plugins.authentic.npcs.shilo.Obli" [] {
        shop: Shop,
    }
    methods {
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| Obli::of(this).on_talk_npc(player, n);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| Obli::of(this).block_talk_npc(player, n);
        ABSTRACT_SHOP_GET_SHOPS: fn(&Obj, &World) -> Array<Shop> = |this, world| Obli::of(this).get_shops(world);
        ABSTRACT_SHOP_IS_MEMBERS: fn(&Obj) -> bool = |this| Obli::of(this).is_members();
        ABSTRACT_SHOP_GET_SHOP: fn(&Obj) -> Shop = |this| Obli::of(this).get_shop();
    }
}

impl Obli {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractShop::init(self);
        self.f().shop.set(Shop::new_6(true, 15000, 150, 50, 2, &arr!([Item::new_int_int(ItemId::TINDERBOX.id(), 2), Item::new_int_int(ItemId::EMPTY_VIAL.id(), 20), Item::new_int_int(ItemId::PESTLE_AND_MORTAR.id(), 3), Item::new_int_int(ItemId::POT.id(), 3), Item::new_int_int(ItemId::BRONZE_AXE.id(), 3), Item::new_int_int(ItemId::BRONZE_PICKAXE.id(), 2), Item::new_int_int(ItemId::IRON_AXE.id(), 5), Item::new_int_int(ItemId::LEATHER_ARMOUR.id(), 12), Item::new_int_int(ItemId::LEATHER_GLOVES.id(), 10), Item::new_int_int(ItemId::BOOTS.id(), 10), Item::new_int_int(ItemId::COOKEDMEAT.id(), 2), Item::new_int_int(ItemId::BREAD.id(), 10), Item::new_int_int(ItemId::BRONZE_BAR.id(), 10), Item::new_int_int(ItemId::SPADE.id(), 10), Item::new_int_int(ItemId::UNLIT_CANDLE.id(), 10), Item::new_int_int(ItemId::UNLIT_TORCH.id(), 10), Item::new_int_int(ItemId::CHISEL.id(), 10), Item::new_int_int(ItemId::HAMMER.id(), 10), Item::new_int_int(ItemId::PAPYRUS.id(), 50), Item::new_int_int(ItemId::A_LUMP_OF_CHARCOAL.id(), 50), Item::new_int_int(ItemId::SLEEPING_BAG.id(), 10), Item::new_int_int(ItemId::MACHETTE.id(), 50)])));
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::OBLI.id() {
                Functions::npcsay(player, n, &arr!([s("Welcome to Obli's General Store Bwana!"), s("Would you like to see my items?")])).await;
                let menu: i32 = Functions::multi_3(player, n, &arr!([s("Yes please!"), s("No, but thanks for the offer.")])).await;
                if menu == 0 {
                    player.set_accessing_shop(&self.f().shop.get());
                    ActionSender::show_shop(player, &self.f().shop.get());
                } else if menu == 1 {
                    Functions::npcsay(player, n, &arr!([s("That's fine and thanks for your interest.")])).await;
                }
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::OBLI.id();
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
