// Translated from com.openrsc.server.plugins.authentic.npcs.lumbridge.BobsAxes by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub BobsAxes(BobsAxesFields): AbstractShop, "com.openrsc.server.plugins.authentic.npcs.lumbridge.BobsAxes" [] {
        shop: Shop,
    }
    methods {
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, npc| BobsAxes::of(this).block_talk_npc(player, npc);
        ABSTRACT_SHOP_GET_SHOPS: fn(&Obj, &World) -> Array<Shop> = |this, world| BobsAxes::of(this).get_shops(world);
        ABSTRACT_SHOP_IS_MEMBERS: fn(&Obj) -> bool = |this| BobsAxes::of(this).is_members();
        ABSTRACT_SHOP_GET_SHOP: fn(&Obj) -> Shop = |this| BobsAxes::of(this).get_shop();
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, npc| BobsAxes::of(this).on_talk_npc(player, npc);
    }
}

impl BobsAxes {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractShop::init(self);
        self.f().shop.set(Shop::new_6(false, 15000, 100, 60, 2, &arr!([Item::new_int_int(ItemId::BRONZE_PICKAXE.id(), 5), Item::new_int_int(ItemId::BRONZE_AXE.id(), 10), Item::new_int_int(ItemId::IRON_AXE.id(), 5), Item::new_int_int(ItemId::STEEL_AXE.id(), 3), Item::new_int_int(ItemId::IRON_BATTLE_AXE.id(), 5), Item::new_int_int(ItemId::STEEL_BATTLE_AXE.id(), 2), Item::new_int_int(ItemId::MITHRIL_BATTLE_AXE.id(), 1)])));
    }
    pub fn block_talk_npc(&self, player: &Player, npc: &Npc) -> bool {
        return npc.get_id() == NpcId::BOB.id();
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
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, npc: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            RuneScript::npcsay(&arr!([s("Hello. How can I help you?")])).await;
            let options: List<Str> = List::<Str>::new();
            options.add(&s("Give me a quest!"));
            options.add(&s("Have you anything to sell?"));
            let option: i32 = RuneScript::multi(&options.to_array()).await;
            'cases1: {
                match option {
                    0 => {
                        RuneScript::npcsay(&arr!([s("Get yer own!")])).await;
                    }
                    1 => {
                        RuneScript::npcsay(&arr!([s("Yes, I buy and sell axes, take your pick! (or axe)")])).await;
                        player.set_accessing_shop(&self.f().shop.get());
                        ActionSender::show_shop(player, &self.f().shop.get());
                    }
                    2 => {
                        break 'cases1;
                    }
                    _ => {}
                }
            }
        })
    }
}
