// Translated from com.openrsc.server.plugins.authentic.minigames.mage_arena.Chamber_Guardian by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub ChamberGuardian(ChamberGuardianFields): AbstractShop, "com.openrsc.server.plugins.authentic.minigames.mage_arena.Chamber_Guardian" [] {
        shop: Shop,
    }
    methods {
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| ChamberGuardian::of(this).on_talk_npc(player, n);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| ChamberGuardian::of(this).block_talk_npc(player, n);
        ABSTRACT_SHOP_GET_SHOPS: fn(&Obj, &World) -> Array<Shop> = |this, world| ChamberGuardian::of(this).get_shops(world);
        ABSTRACT_SHOP_IS_MEMBERS: fn(&Obj) -> bool = |this| ChamberGuardian::of(this).is_members();
        ABSTRACT_SHOP_GET_SHOP: fn(&Obj) -> Shop = |this| ChamberGuardian::of(this).get_shop();
    }
}

impl ChamberGuardian {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractShop::init(self);
        self.f().shop.set(Shop::new_6(true, 60000 * 5, 100, 60, 2, &arr!([Item::new_int_int(ItemId::STAFF_OF_ZAMORAK.id(), 5), Item::new_int_int(ItemId::STAFF_OF_SARADOMIN.id(), 5), Item::new_int_int(ItemId::STAFF_OF_GUTHIX.id(), 5)])));
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if player.get_cache().has_key(&s("mage_arena")) && player.get_cache().get_int(&s("mage_arena")) == 2 {
                Functions::say_3(player, n, &arr!([s("hello my friend, kolodion sent me down")])).await;
                Functions::npcsay(player, n, &arr!([s("sssshhh...the gods are talking..i can hear their whispers"), s("..can you hear them adventurer...they're calling you")])).await;
                Functions::say_3(player, n, &arr!([s("erm...ok!")])).await;
                Functions::npcsay(player, n, &arr!([s("go and chant to the the sacred stone of your chosen god"), s("you will be rewarded")])).await;
                Functions::say_3(player, n, &arr!([s("ok?")])).await;
                Functions::npcsay(player, n, &arr!([s("once you're done come back to me..."), s("...and i'll supply you with a mage staff ready for battle")])).await;
                player.get_cache().set(&s("mage_arena"), 3);
            } else if player.get_cache().has_key(&s("mage_arena")) && player.get_cache().get_int(&s("mage_arena")) == 3 && (player.get_carried_items().has_catalog_id_2(ItemId::ZAMORAK_CAPE.id(), &Optional::of(&Some(false))) || player.get_carried_items().has_catalog_id_2(ItemId::SARADOMIN_CAPE.id(), &Optional::of(&Some(false))) || player.get_carried_items().has_catalog_id_2(ItemId::GUTHIX_CAPE.id(), &Optional::of(&Some(false)))) {
                Functions::npcsay(player, n, &arr!([s("hello adventurer, have you made your choice?")])).await;
                Functions::say_3(player, n, &arr!([s("i have")])).await;
                Functions::npcsay(player, n, &arr!([s("good, good .. i hope you chose well"), s("you will have been rewarded with a magic cape"), s("now i will give you a magic staff"), s("these are all the weapons and armour you'll need here")])).await;
                player.message(&s("the mage guardian gives you a magic staff"));
                if player.get_carried_items().has_catalog_id_2(ItemId::ZAMORAK_CAPE.id(), &Optional::of(&Some(false))) {
                    Functions::give(player, ItemId::STAFF_OF_ZAMORAK.id(), 1);
                } else if player.get_carried_items().has_catalog_id_2(ItemId::SARADOMIN_CAPE.id(), &Optional::of(&Some(false))) {
                    Functions::give(player, ItemId::STAFF_OF_SARADOMIN.id(), 1);
                } else if player.get_carried_items().has_catalog_id_2(ItemId::GUTHIX_CAPE.id(), &Optional::of(&Some(false))) {
                    Functions::give(player, ItemId::STAFF_OF_GUTHIX.id(), 1);
                }
                player.get_cache().set(&s("mage_arena"), 4);
            } else if player.get_cache().has_key(&s("mage_arena")) && player.get_cache().get_int(&s("mage_arena")) == 4 {
                Functions::say_3(player, n, &arr!([s("hello again")])).await;
                Functions::npcsay(player, n, &arr!([s("hello adventurer, are you looking for another staff?")])).await;
                let choice: i32 = Functions::multi_3(player, n, &arr!([s("what do you have to offer?"), s("no thanks"), s("tell me what you know about the charge spell?")])).await;
                if choice == 0 {
                    Functions::npcsay(player, n, &arr!([s("take a look")])).await;
                    player.set_accessing_shop(&self.f().shop.get());
                    ActionSender::show_shop(player, &self.f().shop.get());
                } else if choice == 1 {
                    Functions::npcsay(player, n, &arr!([s("well, let me know if you need one")])).await;
                } else if choice == 2 {
                    Functions::npcsay(player, n, &arr!([s("we believe the spells are gifts from the gods"), s("the charge spell draws even more power from the cosmos"), s("while wearing a matching cape and staff"), s("it will double the damage caused by ..."), s("battle mage spells for several minutes")])).await;
                    Functions::say_3(player, n, &arr!([s("good stuff")])).await;
                }
            } else {
                Functions::npcsay(player, n, &arr!([s("hello adventurer, have you made your choice?")])).await;
                Functions::say_3(player, n, &arr!([s("no, not yet.")])).await;
                Functions::npcsay(player, n, &arr!([s("once you're done come back to me..."), s("...and i'll supply you with a mage staff ready for battle")])).await;
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::CHAMBER_GUARDIAN.id();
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
