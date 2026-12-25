// Translated from com.openrsc.server.plugins.authentic.npcs.varrock.ThessaliasClothes by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub ThessaliasClothes(ThessaliasClothesFields): AbstractShop, "com.openrsc.server.plugins.authentic.npcs.varrock.ThessaliasClothes" [TakeObjTrigger] {
        shop: Shop,
    }
    methods {
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| ThessaliasClothes::of(this).block_talk_npc(player, n);
        ABSTRACT_SHOP_GET_SHOPS: fn(&Obj, &World) -> Array<Shop> = |this, world| ThessaliasClothes::of(this).get_shops(world);
        ABSTRACT_SHOP_IS_MEMBERS: fn(&Obj) -> bool = |this| ThessaliasClothes::of(this).is_members();
        ABSTRACT_SHOP_GET_SHOP: fn(&Obj) -> Shop = |this| ThessaliasClothes::of(this).get_shop();
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| ThessaliasClothes::of(this).on_talk_npc(player, n);
        TAKE_OBJ_TRIGGER_ON_TAKE_OBJ: for<'b> fn(&'b Obj, &'b Player, &'b GroundItem) -> Later<'b, ()> = |this, player, i| ThessaliasClothes::of(this).on_take_obj(player, i);
        TAKE_OBJ_TRIGGER_BLOCK_TAKE_OBJ: fn(&Obj, &Player, &GroundItem) -> bool = |this, player, i| ThessaliasClothes::of(this).block_take_obj(player, i);
    }
}

impl ThessaliasClothes {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractShop::init(self);
        self.f().shop.set(Shop::new_6(false, 30000, 100, 55, 3, &arr!([Item::new_int_int(ItemId::WHITE_APRON.id(), 3), Item::new_int_int(ItemId::LEATHER_ARMOUR.id(), 12), Item::new_int_int(ItemId::LEATHER_GLOVES.id(), 10), Item::new_int_int(ItemId::BOOTS.id(), 10), Item::new_int_int(ItemId::BROWN_APRON.id(), 1), Item::new_int_int(ItemId::PINK_SKIRT.id(), 5), Item::new_int_int(ItemId::BLACK_SKIRT.id(), 3), Item::new_int_int(ItemId::BLUE_SKIRT.id(), 2), Item::new_int_int(ItemId::RED_CAPE.id(), 4), Item::new_int_int(ItemId::SILK.id(), 5), Item::new_int_int(ItemId::PRIEST_ROBE.id(), 3), Item::new_int_int(ItemId::PRIEST_GOWN.id(), 3)])));
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::THESSALIA.id();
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
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::say_3(player, n, &arr!([s("Hello")])).await;
            if self.check_one_time_uranium_holiday_items(player, n).await {
                return;
            }
            Functions::npcsay(player, n, &arr!([s("Do you want to buy any fine clothes?")])).await;
            let ears: bool = player.get_carried_items().has_catalog_id(ItemId::BUNNY_EARS.id()) || player.get_bank().count_id(ItemId::BUNNY_EARS.id()) > 0;
            let scythe: bool = player.get_carried_items().has_catalog_id(ItemId::SCYTHE.id()) || player.get_bank().count_id(ItemId::SCYTHE.id()) > 0;
            let mut bunny_ring: bool = false;
            let mut egg_ring: bool = false;
            let mut skull_ring: bool = false;
            let mut pride_cape: bool = false;
            let options: List<Str> = List::<Str>::new();
            let option_scythe: Str = s("I have lost my scythe can I get another one please?");
            if player.get_cache().has_key(&s("scythe")) && !scythe {
                options.add(&option_scythe);
            }
            let option_ears: Str = s("I have lost my bunny ears can I get some more please?");
            if player.get_cache().has_key(&s("bunny_ears")) && !ears {
                options.add(&option_ears);
            }
            let option_bunny_ring: Str = s("I have lost my bunny ring can I get another one please?");
            if player.get_cache().has_key(&s("ester_rings")) && !bunny_ring {
                options.add(&option_bunny_ring);
            }
            let option_egg_ring: Str = s("I have lost my egg ring can I get another one please?");
            if player.get_cache().has_key(&s("ester_rings")) && !egg_ring {
                options.add(&option_egg_ring);
            }
            let option_pride_cape: Str = s("Can I get another cape of inclusion please?");
            if player.get_cache().has_key(&s("pride_cape")) && !pride_cape {
                options.add(&option_pride_cape);
            }
            let option_skull_ring: Str = s("I have lost my skull ring can I get another one please?");
            let option_shop: Str = s("What have you got?");
            options.add(&option_shop);
            let option_bye: Str = s("No, thank you");
            options.add(&option_bye);
            let option: i32 = Functions::multi_4(player, n, false, &options.to_array()).await;
            if option == -1 {
                return;
            }
            if options.get(option).equals_ignore_case(&option_scythe) {
                Functions::say_3(player, n, &arr!([s("I have lost my scythe can I get another please?")])).await;
                Functions::npcsay(player, n, &arr!([s("Ohh you poor dear, I have another here")])).await;
                player.message(&s("Thessalia gives you a new scythe"));
                Functions::give(player, ItemId::SCYTHE.id(), 1);
            } else if options.get(option).equals_ignore_case(&option_ears) {
                Functions::say_3(player, n, &arr!([s("I have lost my bunny ears can I get some more please?")])).await;
                Functions::npcsay(player, n, &arr!([s("Ohh you poor dear, I have some more here")])).await;
                player.message(&s("Thessalia gives you some new bunny ears"));
                Functions::give(player, ItemId::BUNNY_EARS.id(), 1);
            } else if options.get(option).equals_ignore_case(&option_shop) {
                Functions::say_3(player, n, &arr!([s("What have you got?")])).await;
                player.set_accessing_shop(&self.f().shop.get());
                ActionSender::show_shop(player, &self.f().shop.get());
            } else if options.get(option).equals(&option_bunny_ring) {
                Functions::say_3(player, n, &arr!([option_bunny_ring.clone()])).await;
                Functions::npcsay(player, n, &arr!([s("Ohh you poor dear, I have another here")])).await;
                player.message(&s("Thessalia gives you a new bunny ring"));
                Functions::give(player, ItemId::RING_OF_BUNNY.id(), 1);
            } else if options.get(option).equals(&option_egg_ring) {
                Functions::say_3(player, n, &arr!([option_egg_ring.clone()])).await;
                Functions::npcsay(player, n, &arr!([s("Ohh you poor dear, I have another here")])).await;
                player.message(&s("Thessalia gives you a new egg ring"));
                Functions::give(player, ItemId::RING_OF_EGG.id(), 1);
            } else if options.get(option).equals(&option_pride_cape) {
                Functions::say_3(player, n, &arr!([option_pride_cape.clone()])).await;
                Functions::npcsay(player, n, &arr!([s("Ohh you poor dear, I have another here")])).await;
                player.message(&s("Thessalia gives you a new cape of inclusion"));
                Functions::give(player, ItemId::CAPE_OF_INCLUSION.id(), 1);
            } else if options.get(option).equals(&option_skull_ring) {
                Functions::say_3(player, n, &arr!([option_skull_ring.clone()])).await;
                Functions::npcsay(player, n, &arr!([s("Ohh you poor dear, I have another here")])).await;
                player.message(&s("Thessalia gives you a new skull ring"));
                Functions::give(player, ItemId::RING_OF_SKULL.id(), 1);
            } else {
                Functions::say_3(player, n, &arr!([s("No, thank you")])).await;
            }
        })
    }
    pub fn check_one_time_uranium_holiday_items<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, bool> {
        Box::pin(async move {
            let current_time: i64 = Date::new().get_time() / 1000;
            if current_time >= 1635638400 && current_time < 1636848000 {
                if player.get_cache().has_key(&s("pumpkin_voucher")) {
                    Functions::npcsay(player, n, &arr!([s("Hey! thanks for coming to see me")])).await;
                    Functions::npcsay(player, n, &arr!([s("Someone came and left some pumpkins for you")])).await;
                    Functions::npcsay(player, n, &arr!([s("They also left a message")])).await;
                    Functions::npcsay(player, n, &arr!([s("@cya@\"Speak to the Witch in Rimmington on RSC Cabbage and Coleslaw\"")])).await;
                    Functions::npcsay(player, n, &arr!([s("@cya@\"for a special custom Holiday Quest!\"")])).await;
                    Functions::npcsay(player, n, &arr!([s("Anyway, here's your pumpkins")])).await;
                    let allocated_pumpkins: i32 = player.get_cache().get_int(&s("pumpkin_voucher"));
                    player.get_cache().remove(&s("pumpkin_voucher"));
                    Functions::give(player, ItemId::PUMPKIN.id(), allocated_pumpkins);
                    player.get_cache().store_string_long(&s("redeemed_pumpkins"), allocated_pumpkins as i64);
                    Functions::npcsay(player, n, &arr!([s("I got kind of hungry so I ate one of them")])).await;
                    Functions::npcsay(player, n, &arr!([s("Hope you don't mind. They're really good!")])).await;
                    player.player_server_message(MessageType::QUEST, &s("@or2@Happy Halloween!"));
                    return true;
                }
            } else if current_time >= 1640390400 && current_time < 1641600000 {
                if player.get_cache().has_key(&s("cracker_voucher")) {
                    Functions::npcsay(player, n, &arr!([s("Hey! thanks for coming to see me")])).await;
                    Functions::npcsay(player, n, &arr!([s("Someone came and left some crackers for you")])).await;
                    Functions::npcsay(player, n, &arr!([s("They also left a message")])).await;
                    Functions::npcsay(player, n, &arr!([s("@cya@\"Come check out RSC Cabbage and Coleslaw\"")])).await;
                    Functions::npcsay(player, n, &arr!([s("@cya@\"and meet Santa!!\"")])).await;
                    Functions::npcsay(player, n, &arr!([s("Anyway, here's your crackers")])).await;
                    let allocated_crackers: i32 = player.get_cache().get_int(&s("cracker_voucher"));
                    player.get_cache().remove(&s("cracker_voucher"));
                    Functions::give(player, ItemId::CHRISTMAS_CRACKER.id(), allocated_crackers);
                    player.get_cache().store_string_long(&s("redeemed_crackers"), allocated_crackers as i64);
                    Functions::npcsay(player, n, &arr!([s("I've got to say, even though they're crackers")])).await;
                    Functions::npcsay(player, n, &arr!([s("they don't taste very good")])).await;
                    Functions::npcsay(player, n, &arr!([s("I tried to eat one but i bit into some unrefined silver instead")])).await;
                    Functions::npcsay(player, n, &arr!([s("Really bizarre")])).await;
                    player.player_server_message(MessageType::QUEST, &s("@red@M@whi@e@gre@r@whi@r@red@y @red@C@whi@h@gre@r@whi@i@red@s@whi@t@gre@m@whi@a@red@s@whi@!"));
                    return true;
                }
            } else if current_time >= 1650153600 && current_time < 1651363200 {
                if player.get_cache().has_key(&s("easter_egg_voucher")) {
                    Functions::npcsay(player, n, &arr!([s("Hey! thanks for coming to see me")])).await;
                    Functions::npcsay(player, n, &arr!([s("Someone came and left some easter eggs for you")])).await;
                    Functions::npcsay(player, n, &arr!([s("They also left a message")])).await;
                    Functions::npcsay(player, n, &arr!([s("@cya@\"Come check out RSC Cabbage and Coleslaw\"")])).await;
                    Functions::npcsay(player, n, &arr!([s("@cya@\"for a special custom Holiday Quest in Lumbridge Swamp!\"")])).await;
                    Functions::npcsay(player, n, &arr!([s("Anyway, here's your easter eggs")])).await;
                    let allocated_eggs: i32 = player.get_cache().get_int(&s("easter_egg_voucher"));
                    player.get_cache().remove(&s("easter_egg_voucher"));
                    Functions::give(player, ItemId::EASTER_EGG.id(), allocated_eggs);
                    player.get_cache().store_string_long(&s("redeemed_easter_eggs"), allocated_eggs as i64);
                    Functions::npcsay(player, n, &arr!([s("I got kind of hungry so I ate one of them")])).await;
                    Functions::npcsay(player, n, &arr!([s("Sorry about that")])).await;
                    Functions::npcsay(player, n, &arr!([s("But the chocolate is really good stuff")])).await;
                    Functions::npcsay(player, n, &arr!([s("Probably straight from Karamja")])).await;
                    Functions::npcsay(player, n, &arr!([s("Hope you enjoy them too!")])).await;
                    player.player_server_message(MessageType::QUEST, &s("@mag@H@yel@a@cya@p@yel@p@mag@y @cya@E@yel@a@mag@s@yel@t@cya@e@yel@r@mag@!"));
                    return true;
                }
            } else if current_time >= 1667174400 && current_time < 1668384000 {
                if player.get_cache().has_key(&s("halloween_mask_voucher")) {
                    Functions::npcsay(player, n, &arr!([s("Hey! thanks for coming to see me")])).await;
                    Functions::npcsay(player, n, &arr!([s("Someone came and left some mask samples in my store")])).await;
                    let allocated_masks: i32 = player.get_cache().get_int(&s("halloween_mask_voucher"));
                    let spaces_required: i32 = allocated_masks * 3;
                    if player.get_carried_items().get_inventory().get_free_slots() < spaces_required {
                        Functions::npcsay(player, n, &arr!([s("There's a lot of them though")])).await;
                        Functions::npcsay(player, n, &arr!([cat!("come back when you can carry at least ", spaces_required, " masks")])).await;
                        return true;
                    }
                    Functions::npcsay(player, n, &arr!([s("They wanted me to sell them but honestly")])).await;
                    Functions::npcsay(player, n, &arr!([s("They're really niche and not that great quality")])).await;
                    Functions::npcsay(player, n, &arr!([s("You can have them if you want")])).await;
                    player.get_cache().remove(&s("halloween_mask_voucher"));
                    Functions::give(player, ItemId::RED_HALLOWEEN_MASK.id(), allocated_masks);
                    Functions::give(player, ItemId::GREEN_HALLOWEEN_MASK.id(), allocated_masks);
                    Functions::give(player, ItemId::BLUE_HALLOWEEN_MASK.id(), allocated_masks);
                    player.get_cache().store_string_long(&s("redeemed_halloween_masks"), allocated_masks as i64);
                    Functions::npcsay(player, n, &arr!([s("They also left a message")])).await;
                    Functions::npcsay(player, n, &arr!([s("@cya@\"Speak to the Witch in Rimmington on RSC Cabbage and Coleslaw\"")])).await;
                    Functions::npcsay(player, n, &arr!([s("@cya@\"for a special custom Holiday Quest!\"")])).await;
                    player.player_server_message(MessageType::QUEST, &s("@or2@Happy Halloween!"));
                    return true;
                }
            } else if current_time >= 1671926400 && current_time < 1673136000 {
                if player.get_cache().has_key(&s("santas_hat_voucher")) {
                    Functions::npcsay(player, n, &arr!([s("Hey! thanks for coming to see me")])).await;
                    if player.get_cache().has_key(&s("redeemed_halloween_masks")) {
                        Functions::npcsay(player, n, &arr!([s("That guy came back and this time left some Santa hat samples for me to sell")])).await;
                    } else {
                        Functions::npcsay(player, n, &arr!([s("Some guy came and left some Santa hat samples for me to sell")])).await;
                    }
                    Functions::npcsay(player, n, &arr!([s("They're actually pretty good quality")])).await;
                    Functions::npcsay(player, n, &arr!([s("and the white puffs taste good")])).await;
                    Functions::npcsay(player, n, &arr!([s("but I really can't see a large market for them")])).await;
                    Functions::npcsay(player, n, &arr!([s("So you can have them if you want")])).await;
                    let allocated_santas_hats: i32 = player.get_cache().get_int(&s("santas_hat_voucher"));
                    player.get_cache().remove(&s("santas_hat_voucher"));
                    Functions::give(player, ItemId::SANTAS_HAT.id(), allocated_santas_hats);
                    player.get_cache().store_string_long(&s("redeemed_santas_hats"), allocated_santas_hats as i64);
                    player.player_server_message(MessageType::QUEST, &s("@red@M@whi@e@gre@r@whi@r@red@y @red@C@whi@h@gre@r@whi@i@red@s@whi@t@gre@m@whi@a@red@s@whi@!"));
                    return true;
                }
            }
            return false;
        })
    }
    pub fn on_take_obj<'a>(&'a self, player: &'a Player, i: &'a GroundItem) -> Later<'a, ()> {
        Box::pin(async move {
            if i.get_id() == ItemId::BUNNY_EARS.id() {
                if !player.is_admin() {
                    if player.get_carried_items().has_catalog_id(ItemId::BUNNY_EARS.id()) || player.get_bank().count_id(ItemId::BUNNY_EARS.id()) > 0 {
                        player.message(&s("You don't need another set of bunny ears"));
                        player.message(&s("You only have one head"));
                        return;
                    }
                }
                if !player.get_cache().has_key(&s("bunny_ears")) || player.get_cache().get_int(&s("bunny_ears")) == 0 {
                    player.get_cache().put(&s("bunny_ears"), &LocalDate::now().get_year().obj());
                }
            } else if i.get_id() == ItemId::SCYTHE.id() {
                if !player.is_admin() {
                    if player.get_carried_items().has_catalog_id(ItemId::SCYTHE.id()) || player.get_bank().count_id(ItemId::SCYTHE.id()) > 0 {
                        player.message(&s("You don't need another scythe"));
                        player.message(&s("You already have one"));
                        return;
                    }
                }
                if !player.get_cache().has_key(&s("scythe")) || player.get_cache().get_int(&s("scythe")) == 0 {
                    player.get_cache().put(&s("scythe"), &LocalDate::now().get_year().obj());
                }
            } else if i.get_id() == ItemId::RING_OF_EGG.id() {
                if !player.is_admin() {
                    if player.get_carried_items().has_catalog_id(ItemId::RING_OF_EGG.id()) || player.get_bank().count_id(ItemId::RING_OF_EGG.id()) > 0 {
                        player.message(&s("You don't need another egg ring"));
                        player.message(&s("You already have one"));
                        return;
                    }
                }
            } else if i.get_id() == ItemId::RING_OF_BUNNY.id() {
                if !player.is_admin() {
                    if player.get_carried_items().has_catalog_id(ItemId::RING_OF_BUNNY.id()) || player.get_bank().count_id(ItemId::RING_OF_BUNNY.id()) > 0 {
                        player.message(&s("You don't need another bunny ring"));
                        player.message(&s("You already have one"));
                        return;
                    }
                }
            } else if i.get_id() == ItemId::CAPE_OF_INCLUSION.id() {
                if !player.is_admin() {
                    if player.get_carried_items().has_catalog_id(ItemId::CAPE_OF_INCLUSION.id()) || player.get_bank().count_id(ItemId::CAPE_OF_INCLUSION.id()) > 0 {
                        player.message(&s("You don't need another cape"));
                        player.message(&s("You already have one"));
                        return;
                    }
                }
            }
            player.ground_item_take(i);
        })
    }
    pub fn block_take_obj(&self, player: &Player, i: &GroundItem) -> bool {
        return i.get_id() == ItemId::BUNNY_EARS.id() || i.get_id() == ItemId::SCYTHE.id() || i.get_id() == ItemId::RING_OF_BUNNY.id() || i.get_id() == ItemId::RING_OF_EGG.id() || i.get_id() == ItemId::CAPE_OF_INCLUSION.id();
    }
}
