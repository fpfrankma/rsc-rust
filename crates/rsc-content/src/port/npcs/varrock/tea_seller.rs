// Translated from com.openrsc.server.plugins.authentic.npcs.varrock.TeaSeller by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub TeaSeller(TeaSellerFields): AbstractShop, "com.openrsc.server.plugins.authentic.npcs.varrock.TeaSeller" [TakeObjTrigger] {
        shop: Shop,
    }
    methods {
        TAKE_OBJ_TRIGGER_BLOCK_TAKE_OBJ: fn(&Obj, &Player, &GroundItem) -> bool = |this, player, i| TeaSeller::of(this).block_take_obj(player, i);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| TeaSeller::of(this).block_talk_npc(player, n);
        ABSTRACT_SHOP_GET_SHOPS: fn(&Obj, &World) -> Array<Shop> = |this, world| TeaSeller::of(this).get_shops(world);
        ABSTRACT_SHOP_IS_MEMBERS: fn(&Obj) -> bool = |this| TeaSeller::of(this).is_members();
        ABSTRACT_SHOP_GET_SHOP: fn(&Obj) -> Shop = |this| TeaSeller::of(this).get_shop();
        TAKE_OBJ_TRIGGER_ON_TAKE_OBJ: for<'b> fn(&'b Obj, &'b Player, &'b GroundItem) -> Later<'b, ()> = |this, player, i| TeaSeller::of(this).on_take_obj(player, i);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| TeaSeller::of(this).on_talk_npc(player, n);
    }
}

impl TeaSeller {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractShop::init(self);
        self.f().shop.set(Shop::new_6(false, 30000, 100, 60, 2, &arr!([Item::new_int_int(ItemId::CUP_OF_TEA.id(), 20)])));
    }
    pub fn block_take_obj(&self, player: &Player, i: &GroundItem) -> bool {
        return i.get_id() == ItemId::DISPLAY_TEA.id();
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::TEA_SELLER.id();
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
    pub fn on_take_obj<'a>(&'a self, player: &'a Player, i: &'a GroundItem) -> Later<'a, ()> {
        Box::pin(async move {
            if i.get_id() == ItemId::DISPLAY_TEA.id() {
                let n: Npc = player.get_world().get_npc_by_id(NpcId::TEA_SELLER.id());
                if n.is_null() {
                    return;
                }
                Functions::npcsay(player, &n, &arr!([s("Hey ! get your hands off that tea !"), s("That's for display purposes only"), s("Im not running a charity here !")])).await;
            }
        })
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if !player.get_world().get_server().get_config().f().member_world.get() {
                return;
            }
            Functions::npcsay(player, n, &arr!([s("Greetings!"), s("Are you in need of refreshment ?")])).await;
            let options: Array<Str> = arr!([s("Yes please"), s("No thanks"), s("What are you selling ?")]);
            let option: i32 = Functions::multi_3(player, n, &options).await;
            match option {
                0 => {
                    player.set_accessing_shop(&self.f().shop.get());
                    ActionSender::show_shop(player, &self.f().shop.get());
                }
                1 => {
                    Functions::npcsay(player, n, &arr!([s("Well, if you're sure"), s("You know where to come if you do !")])).await;
                }
                2 => {
                    Functions::npcsay(player, n, &arr!([s("Only the most delicious infusion"), s("Of the leaves of the tea plant"), s("Grown in the exotic regions of this world..."), s("Buy yourself a cup !")])).await;
                }
                _ => {}
            }
        })
    }
}
