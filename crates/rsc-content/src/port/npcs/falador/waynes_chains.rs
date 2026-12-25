// Translated from com.openrsc.server.plugins.authentic.npcs.falador.WaynesChains by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub WaynesChains(WaynesChainsFields): AbstractShop, "com.openrsc.server.plugins.authentic.npcs.falador.WaynesChains" [] {
        shop: Shop,
    }
    methods {
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| WaynesChains::of(this).block_talk_npc(player, n);
        ABSTRACT_SHOP_GET_SHOPS: fn(&Obj, &World) -> Array<Shop> = |this, world| WaynesChains::of(this).get_shops(world);
        ABSTRACT_SHOP_IS_MEMBERS: fn(&Obj) -> bool = |this| WaynesChains::of(this).is_members();
        ABSTRACT_SHOP_GET_SHOP: fn(&Obj) -> Shop = |this| WaynesChains::of(this).get_shop();
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| WaynesChains::of(this).on_talk_npc(player, n);
    }
}

impl WaynesChains {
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
        return n.get_id() == NpcId::WAYNE.id();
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
    pub fn get_shop_1(&self, world: &World) -> Shop {
        if self.f().shop.get().is_null() {
            self.f().shop.set(Shop::new_6(false, 25000, 100, 65, 1, &arr!([Item::new_int_int(ItemId::BRONZE_CHAIN_MAIL_BODY.id(), 3), Item::new_int_int(ItemId::IRON_CHAIN_MAIL_BODY.id(), 2), Item::new_int_int(ItemId::STEEL_CHAIN_MAIL_BODY.id(), 1), Item::new_int_int(ItemId::BLACK_CHAIN_MAIL_BODY.id(), 1), Item::new_int_int(ItemId::MITHRIL_CHAIN_MAIL_BODY.id(), 1), Item::new_int_int(ItemId::ADAMANTITE_CHAIN_MAIL_BODY.id(), 1)])));
        }
        return self.f().shop.get();
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::WAYNE.id() {
                Functions::npcsay(player, n, &arr!([s("Welcome to Wayne's chains"), s("Do you wanna buy or sell some chain mail?")])).await;
                let options: List<Str> = List::<Str>::new();
                options.add(&s("Yes please"));
                options.add(&s("No thanks"));
                if player.get_cache().has_key(&s("miniquest_dwarf_youth_rescue")) && player.get_cache().get_int(&s("miniquest_dwarf_youth_rescue")) == 2 {
                    options.add(&s("I need your help with a special armour"));
                }
                let mut options_array: Array<Str> = Array::<Str>::new(options.size());
                options_array = options.to_array_in(&options_array);
                let option: i32 = Functions::multi_4(player, n, false, &options_array).await;
                if option == 0 {
                    Functions::say_3(player, n, &arr!([s("Yes Please")])).await;
                    player.set_accessing_shop(&self.f().shop.get());
                    ActionSender::show_shop(player, &self.f().shop.get());
                } else if option == 1 {
                    Functions::say_3(player, n, &arr!([s("No thanks")])).await;
                } else if option == 2 {
                    Functions::say_3(player, n, &arr!([s("I need your help with a special armor")])).await;
                    Functions::npcsay(player, n, &arr!([s("special you say? how can I help?")])).await;
                    Functions::say_3(player, n, &arr!([s("Gramat told me you can make dragon scale mail")])).await;
                    Functions::npcsay(player, n, &arr!([s("ah yes. I am able, but it's very difficult"), s("first, you need to bring me the materials"), s("500 dragon metal chains"), s("and 150 chipped dragon scales")])).await;
                    let mut has_chains: bool = false;
                    let mut has_scales: bool = false;
                    if player.get_carried_items().get_inventory().count_id(ItemId::CHIPPED_DRAGON_SCALE.id()) >= 150 {
                        has_scales = true;
                        Functions::say_3(player, n, &arr!([s("i have the scales here")])).await;
                    } else {
                        Functions::say_3(player, n, &arr!([s("i don't seem to have enough scales")])).await;
                    }
                    if player.get_carried_items().get_inventory().count_id(ItemId::DRAGON_METAL_CHAIN.id()) >= 500 {
                        has_chains = true;
                        Functions::say_3(player, n, &arr!([s("i have the chains here")])).await;
                    } else {
                        Functions::say_3(player, n, &arr!([s("i don't seem to have enough chains")])).await;
                    }
                    if has_chains && has_scales {
                        Functions::npcsay(player, n, &arr!([s("great, you have the materials"), s("for my time I also require compensation"), s("how does 500,000 gold pieces sound")])).await;
                        let option2: i32 = Functions::multi_4(player, n, false, &arr!([s("sounds fair"), s("no way")])).await;
                        if option2 == 0 {
                            Functions::say_3(player, n, &arr!([s("sounds fair")])).await;
                            if player.get_carried_items().get_inventory().count_id(ItemId::COINS.id()) < 500000 {
                                Functions::say_3(player, n, &arr!([s("but I'm short at the moment")])).await;
                                Functions::npcsay(player, n, &arr!([s("get the money and return to me")])).await;
                                return;
                            }
                            if player.get_carried_items().remove(&Item::new_int_int(ItemId::CHIPPED_DRAGON_SCALE.id(), 150)) > -1 {
                                if player.get_carried_items().remove(&Item::new_int_int(ItemId::DRAGON_METAL_CHAIN.id(), 500)) > -1 {
                                    if player.get_carried_items().remove(&Item::new_int_int(ItemId::COINS.id(), 500000)) > -1 {
                                        player.message(&s("you hand over the materials and money"));
                                        Functions::delay_1(4).await;
                                        player.message(&s("Wayne flashes a smile"));
                                        Functions::delay_1(4).await;
                                        Functions::npcsay(player, n, &arr!([s("i happen to have one made already"), s("so there's no need for you to wait")])).await;
                                        player.message(&s("Wayne hands you a dragon scale mail"));
                                        Functions::give(player, ItemId::DRAGON_SCALE_MAIL.id(), 1);
                                        Functions::say_3(player, n, &arr!([s("thanks")])).await;
                                        Functions::npcsay(player, n, &arr!([cat!("my pleasure ", player.get_username()), s("if you need my help again"), s("i'm always open")])).await;
                                        player.message(&s("Congratulations! You have received a dragon scale mail"));
                                    }
                                }
                            }
                        } else if option2 == 1 {
                            Functions::say_3(player, n, &arr!([s("no way")])).await;
                            Functions::npcsay(player, n, &arr!([s("suit yourself")])).await;
                        }
                    } else {
                        Functions::npcsay(player, n, &arr!([s("if you're able to gather them"), s("come see me again")])).await;
                    }
                }
            }
        })
    }
}
