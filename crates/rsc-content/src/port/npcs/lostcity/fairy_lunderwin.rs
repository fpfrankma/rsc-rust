// Translated from com.openrsc.server.plugins.authentic.npcs.lostcity.FairyLunderwin by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub FairyLunderwin(FairyLunderwinFields): Obj, "com.openrsc.server.plugins.authentic.npcs.lostcity.FairyLunderwin" [TalkNpcTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| FairyLunderwin::of(this).block_talk_npc(player, n);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| FairyLunderwin::of(this).on_talk_npc(player, n);
    }
}

impl FairyLunderwin {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::FAIRY_LUNDERWIN.id();
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::FAIRY_LUNDERWIN.id() {
                Functions::npcsay(player, n, &arr!([s("I am buying cabbage, we have no such thing where I come from"), s("I pay hansomly for this wounderous object"), s("Would 100 gold coins per cabbage be a fair price?")])).await;
                if player.get_carried_items().has_catalog_id_2(ItemId::CABBAGE.id(), &Optional::of(&Some(false))) || player.get_carried_items().has_catalog_id_2(ItemId::SPECIAL_DEFENSE_CABBAGE.id(), &Optional::of(&Some(false))) {
                    let menu: i32 = Functions::multi_4(player, n, false, &arr!([s("Yes, I will sell you all my cabbages"), s("No, I will keep my cabbbages")])).await;
                    if menu == 0 {
                        Functions::say_3(player, n, &arr!([s("Yes, I will sell you all my cabbages")])).await;
                        while player.get_carried_items().has_catalog_id_2(ItemId::CABBAGE.id(), &Optional::of(&Some(false))) || player.get_carried_items().has_catalog_id_2(ItemId::SPECIAL_DEFENSE_CABBAGE.id(), &Optional::of(&Some(false))) {
                            Functions::mes(&arr!([s("You sell a cabbage")]));
                            Functions::delay().await;
                            if player.get_carried_items().has_catalog_id_2(ItemId::CABBAGE.id(), &Optional::of(&Some(false))) {
                                player.get_carried_items().remove(&Item::new_int_int(ItemId::CABBAGE.id(), 1));
                            } else if player.get_carried_items().has_catalog_id_2(ItemId::SPECIAL_DEFENSE_CABBAGE.id(), &Optional::of(&Some(false))) {
                                player.get_carried_items().remove(&Item::new_int_int(ItemId::SPECIAL_DEFENSE_CABBAGE.id(), 1));
                            }
                            Functions::give(player, ItemId::COINS.id(), 100);
                        }
                        Functions::npcsay(player, n, &arr!([s("Good doing buisness with you")])).await;
                    } else if menu == 1 {
                        Functions::say_3(player, n, &arr!([s("No, I will keep my cabbages")])).await;
                    }
                } else {
                    Functions::say_3(player, n, &arr!([s("Alas I have no cabbages either")])).await;
                }
            }
        })
    }
}
