// Translated from com.openrsc.server.plugins.authentic.npcs.portsarim.WydinsGrocery by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub WydinsGrocery(WydinsGroceryFields): AbstractShop, "com.openrsc.server.plugins.authentic.npcs.portsarim.WydinsGrocery" [OpBoundTrigger] {
        shop: Shop,
    }
    methods {
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| WydinsGrocery::of(this).block_talk_npc(player, n);
        OP_BOUND_TRIGGER_BLOCK_OP_BOUND: fn(&Obj, &Player, &GameObject, Option<i32>) -> bool = |this, player, obj, click| WydinsGrocery::of(this).block_op_bound(player, obj, click);
        ABSTRACT_SHOP_GET_SHOPS: fn(&Obj, &World) -> Array<Shop> = |this, world| WydinsGrocery::of(this).get_shops(world);
        ABSTRACT_SHOP_IS_MEMBERS: fn(&Obj) -> bool = |this| WydinsGrocery::of(this).is_members();
        ABSTRACT_SHOP_GET_SHOP: fn(&Obj) -> Shop = |this| WydinsGrocery::of(this).get_shop();
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| WydinsGrocery::of(this).on_talk_npc(player, n);
        OP_BOUND_TRIGGER_ON_OP_BOUND: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, Option<i32>) -> Later<'b, ()> = |this, player, obj, click| WydinsGrocery::of(this).on_op_bound(player, obj, click);
    }
}

impl WydinsGrocery {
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
        return n.get_id() == NpcId::WYDIN.id();
    }
    pub fn block_op_bound(&self, player: &Player, obj: &GameObject, click: Option<i32>) -> bool {
        return obj.get_id() == 47 && obj.get_x() == 277 && obj.get_y() == 658;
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
            let new_store: bool = player.get_cache().has_key(&s("job_wydin")) || player.get_quest_stage(ServerConstantsQuests::PIRATES_TREASURE) >= 2 || player.get_quest_stage(ServerConstantsQuests::PIRATES_TREASURE) == -1;
            let mut option: i32 = 0;
            if !new_store {
                Functions::npcsay(player, n, &arr!([s("Welcome to my foodstore"), s("Would you like to buy anything")])).await;
                option = Functions::multi_4(player, n, false, &arr!([s("yes please"), s("No thankyou"), s("what can you recommend?")])).await;
                match option {
                    0 => {
                        Functions::say_3(player, n, &arr!([s("Yes please")])).await;
                        player.set_accessing_shop(&self.get_shop_1(&player.get_world()));
                        ActionSender::show_shop(player, &self.get_shop_1(&player.get_world()));
                    }
                    2 => {
                        Functions::say_3(player, n, &arr!([s("What can you recommend?")])).await;
                        Functions::npcsay(player, n, &arr!([s("We have this really exotic fruit"), s("All the way from Karamja"), s("It's called a banana")])).await;
                    }
                    _ => {}
                }
            } else {
                Functions::npcsay(player, n, &arr!([s("Is it nice and tidy round the back now")])).await;
                option = Functions::multi_4(player, n, false, &arr!([s("Yes, can I work out front now?"), s("Yes, are you going to pay me yet?"), s("No it's a complete mess"), s("Can I buy something please?")])).await;
                if option == 0 {
                    Functions::say_3(player, n, &arr!([s("Yes, can I work out front now?")])).await;
                    Functions::npcsay(player, n, &arr!([s("No I'm the one who works here")])).await;
                } else if option == 1 {
                    Functions::say_3(player, n, &arr!([s("Yes, are you going to pay me yet?")])).await;
                    Functions::npcsay(player, n, &arr!([s("Umm no not yet")])).await;
                } else if option == 2 {
                    Functions::say_3(player, n, &arr!([s("No it's a complete mess")])).await;
                    Functions::npcsay(player, n, &arr!([s("Ah well, It'll give you something to do won't it")])).await;
                } else if option == 3 {
                    Functions::say_3(player, n, &arr!([s("Can I buy something please")])).await;
                    Functions::npcsay(player, n, &arr!([s("Yes Ok")])).await;
                    player.set_accessing_shop(&self.get_shop_1(&player.get_world()));
                    ActionSender::show_shop(player, &self.get_shop_1(&player.get_world()));
                }
            }
        })
    }
    pub fn get_shop_1(&self, world: &World) -> Shop {
        if self.f().shop.get().is_null() {
            self.f().shop.set(Shop::new_6(false, 12500, 100, 70, 1, &arr!([Item::new_int_int(ItemId::POT_OF_FLOUR.id(), 3), Item::new_int_int(ItemId::RAW_CHICKEN.id(), 1), Item::new_int_int(ItemId::CABBAGE.id(), 3), Item::new_int_int(ItemId::BANANA.id(), 3), Item::new_int_int(ItemId::REDBERRIES.id(), 1), Item::new_int_int(ItemId::BREAD.id(), 0), Item::new_int_int(ItemId::CHOCOLATE_BAR.id(), 1), Item::new_int_int(ItemId::CHEESE.id(), 3), Item::new_int_int(ItemId::TOMATO.id(), 3), Item::new_int_int(ItemId::POTATO.id(), 1)])));
        }
        return self.f().shop.get();
    }
    pub fn on_op_bound<'a>(&'a self, player: &'a Player, obj: &'a GameObject, click: Option<i32>) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == 47 && obj.get_x() == 277 && obj.get_y() == 658 {
                let n: Npc = player.get_world().get_npc_by_id(NpcId::WYDIN.id());
                if !n.is_null() && !player.get_cache().has_key(&s("job_wydin")) {
                    Functions::npcsay(player, &n, &arr!([s("Heh you can't go in there"), s("Only employees of the grocery store can go in")])).await;
                    let option: i32 = Functions::multi_4(player, &n, false, &arr!([s("Well can I get a job here?"), s("Sorry I didn't realise")])).await;
                    if option == 0 {
                        Functions::say_3(player, &n, &arr!([s("Can I get a job here?")])).await;
                        Functions::npcsay(player, &n, &arr!([s("Well you're keen I'll give you that"), s("Ok I'll give you a go"), s("Have you got your own apron?")])).await;
                        if player.get_carried_items().get_equipment().has_equipped(ItemId::WHITE_APRON.id()) {
                            Functions::say_3(player, &n, &arr!([s("Yes I have one right here")])).await;
                            Functions::npcsay(player, &n, &arr!([s("Wow you are well prepared, you're hired"), s("Go through to the back and tidy up for me please")])).await;
                            player.get_cache().store(&s("job_wydin"), Some(true));
                        } else {
                            Functions::say_3(player, &n, &arr!([s("No")])).await;
                            Functions::npcsay(player, &n, &arr!([s("Well you can't work here unless you have an apron"), s("Health and safety regulations, you understand")])).await;
                        }
                    } else if option == 1 {
                        Functions::say_3(player, &n, &arr!([s("Sorry I didn't realise")])).await;
                    }
                } else {
                    if !player.get_carried_items().get_equipment().has_equipped(ItemId::WHITE_APRON.id()) {
                        Functions::npcsay(player, &n, &arr!([s("Can you put your apron on before going in there please")])).await;
                    } else {
                        if player.get_x() < 277 {
                            Functions::do_door(obj, player);
                            player.teleport_3(277, 658, false);
                        } else {
                            Functions::do_door(obj, player);
                            player.teleport_3(276, 658, false);
                        }
                    }
                }
            }
        })
    }
}
