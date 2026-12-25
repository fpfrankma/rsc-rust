// Translated from com.openrsc.server.plugins.authentic.npcs.grandtree.Rometti by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Rometti(RomettiFields): AbstractShop, "com.openrsc.server.plugins.authentic.npcs.grandtree.Rometti" [] {
        shop: Shop,
    }
    methods {
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| Rometti::of(this).on_talk_npc(player, n);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| Rometti::of(this).block_talk_npc(player, n);
        ABSTRACT_SHOP_GET_SHOPS: fn(&Obj, &World) -> Array<Shop> = |this, world| Rometti::of(this).get_shops(world);
        ABSTRACT_SHOP_IS_MEMBERS: fn(&Obj) -> bool = |this| Rometti::of(this).is_members();
        ABSTRACT_SHOP_GET_SHOP: fn(&Obj) -> Shop = |this| Rometti::of(this).get_shop();
    }
}

impl Rometti {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractShop::init(self);
        self.f().shop.set(Shop::new_6(false, 3000, 100, 55, 1, &arr!([Item::new_int_int(ItemId::GNOME_ROBE_PINK.id(), 5), Item::new_int_int(ItemId::GNOME_ROBE_GREEN.id(), 5), Item::new_int_int(ItemId::GNOME_ROBE_PURPLE.id(), 5), Item::new_int_int(ItemId::GNOME_ROBE_CREAM.id(), 5), Item::new_int_int(ItemId::GNOME_ROBE_BLUE.id(), 5), Item::new_int_int(ItemId::GNOMESHAT_PINK.id(), 5), Item::new_int_int(ItemId::GNOMESHAT_GREEN.id(), 5), Item::new_int_int(ItemId::GNOMESHAT_PURPLE.id(), 5), Item::new_int_int(ItemId::GNOMESHAT_CREAM.id(), 5), Item::new_int_int(ItemId::GNOMESHAT_BLUE.id(), 5), Item::new_int_int(ItemId::GNOME_TOP_PINK.id(), 5), Item::new_int_int(ItemId::GNOME_TOP_GREEN.id(), 5), Item::new_int_int(ItemId::GNOME_TOP_PURPLE.id(), 5), Item::new_int_int(ItemId::GNOME_TOP_CREAM.id(), 5), Item::new_int_int(ItemId::GNOME_TOP_BLUE.id(), 5), Item::new_int_int(ItemId::BOOTS_PINK.id(), 5), Item::new_int_int(ItemId::BOOTS_GREEN.id(), 5), Item::new_int_int(ItemId::BOOTS_PURPLE.id(), 5), Item::new_int_int(ItemId::BOOTS_CREAM.id(), 5), Item::new_int_int(ItemId::BOOTS_BLUE.id(), 5)])));
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::say_3(player, n, &arr!([s("hello")])).await;
            Functions::npcsay(player, n, &arr!([s("hello traveller"), s("have a look at my latest range of gnome fashion"), s("rometti is the ultimate label in gnome high society")])).await;
            Functions::say_3(player, n, &arr!([s("really")])).await;
            Functions::npcsay(player, n, &arr!([s("pastels are all the rage this season")])).await;
            let option: i32 = Functions::multi_4(player, n, false, &arr!([s("i've no time for fashion"), s("ok then let's have a look")])).await;
            match option {
                0 => {
                    Functions::say_3(player, n, &arr!([s("i've no time for fashion")])).await;
                    Functions::npcsay(player, n, &arr!([s("hmm...i did wonder")])).await;
                }
                1 => {
                    Functions::say_3(player, n, &arr!([s("ok then, let's have a look")])).await;
                    player.set_accessing_shop(&self.f().shop.get());
                    ActionSender::show_shop(player, &self.f().shop.get());
                }
                _ => {}
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::ROMETTI.id();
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
