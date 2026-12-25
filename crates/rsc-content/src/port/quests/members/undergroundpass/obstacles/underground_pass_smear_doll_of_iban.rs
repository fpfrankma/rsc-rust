// Translated from com.openrsc.server.plugins.authentic.quests.members.undergroundpass.obstacles.UndergroundPassSmearDollOfIban by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub UndergroundPassSmearDollOfIban(UndergroundPassSmearDollOfIbanFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.undergroundpass.obstacles.UndergroundPassSmearDollOfIban" [UseInvTrigger] {
    }
    methods {
        USE_INV_TRIGGER_BLOCK_USE_INV: fn(&Obj, &Player, Option<i32>, &Item, &Item) -> bool = |this, player, inv_index, item1, item2| UndergroundPassSmearDollOfIban::of(this).block_use_inv(player, inv_index, item1, item2);
        USE_INV_TRIGGER_ON_USE_INV: for<'b> fn(&'b Obj, &'b Player, Option<i32>, &'b Item, &'b Item) -> Later<'b, ()> = |this, player, inv_index, item1, item2| UndergroundPassSmearDollOfIban::of(this).on_use_inv(player, inv_index, item1, item2);
    }
}

impl UndergroundPassSmearDollOfIban {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_use_inv(&self, player: &Player, inv_index: Option<i32>, item1: &Item, item2: &Item) -> bool {
        return Functions::compare_items_ids(item1, item2, ItemId::IBANS_ASHES.id(), ItemId::A_DOLL_OF_IBAN.id()) || Functions::compare_items_ids(item1, item2, ItemId::IBANS_CONSCIENCE.id(), ItemId::A_DOLL_OF_IBAN.id()) || Functions::compare_items_ids(item1, item2, ItemId::IBANS_SHADOW.id(), ItemId::A_DOLL_OF_IBAN.id());
    }
    pub fn on_use_inv<'a>(&'a self, player: &'a Player, inv_index: Option<i32>, item1: &'a Item, item2: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if Functions::compare_items_ids(item1, item2, ItemId::IBANS_ASHES.id(), ItemId::A_DOLL_OF_IBAN.id()) {
                player.message(&s("you rub the ashes into the doll"));
                player.get_carried_items().remove(&Item::new(ItemId::IBANS_ASHES.id()));
                if !player.get_cache().has_key(&s("ash_on_doll")) && player.get_quest_stage(ServerConstantsQuests::UNDERGROUND_PASS) == 6 {
                    player.get_cache().store(&s("ash_on_doll"), Some(true));
                }
            } else if Functions::compare_items_ids(item1, item2, ItemId::IBANS_CONSCIENCE.id(), ItemId::A_DOLL_OF_IBAN.id()) {
                Functions::mes(&arr!([s("you crumble the doves skeleton into dust")]));
                Functions::delay_1(3).await;
                player.message(&s("and rub it into the doll"));
                player.get_carried_items().remove(&Item::new(ItemId::IBANS_CONSCIENCE.id()));
                if !player.get_cache().has_key(&s("cons_on_doll")) && player.get_quest_stage(ServerConstantsQuests::UNDERGROUND_PASS) == 6 {
                    player.get_cache().store(&s("cons_on_doll"), Some(true));
                }
            } else if Functions::compare_items_ids(item1, item2, ItemId::IBANS_SHADOW.id(), ItemId::A_DOLL_OF_IBAN.id()) {
                Functions::mes(&arr!([s("you pour the strange liquid over the doll")]));
                Functions::delay_1(3).await;
                player.message(&s("it seeps into the cotton"));
                player.get_carried_items().remove(&Item::new(ItemId::IBANS_SHADOW.id()));
                if !player.get_cache().has_key(&s("shadow_on_doll")) && player.get_quest_stage(ServerConstantsQuests::UNDERGROUND_PASS) == 6 {
                    player.get_cache().store(&s("shadow_on_doll"), Some(true));
                }
            }
        })
    }
}
