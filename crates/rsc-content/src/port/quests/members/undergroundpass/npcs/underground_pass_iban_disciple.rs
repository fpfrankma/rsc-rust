// Translated from com.openrsc.server.plugins.authentic.quests.members.undergroundpass.npcs.UndergroundPassIbanDisciple by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub UndergroundPassIbanDisciple(UndergroundPassIbanDiscipleFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.undergroundpass.npcs.UndergroundPassIbanDisciple" [TalkNpcTrigger, KillNpcTrigger] {
    }
    methods {
        KILL_NPC_TRIGGER_BLOCK_KILL_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| UndergroundPassIbanDisciple::of(this).block_kill_npc(player, n);
        KILL_NPC_TRIGGER_ON_KILL_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| UndergroundPassIbanDisciple::of(this).on_kill_npc(player, n);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| UndergroundPassIbanDisciple::of(this).on_talk_npc(player, n);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| UndergroundPassIbanDisciple::of(this).block_talk_npc(player, n);
    }
}

impl UndergroundPassIbanDisciple {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_kill_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::IBAN_DISCIPLE.id();
    }
    pub fn on_kill_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::IBAN_DISCIPLE.id() {
                if player.get_quest_stage(ServerConstantsQuests::UNDERGROUND_PASS) == -1 {
                    Functions::mes(&arr!([s("you search the diciples remains")]));
                    Functions::delay_1(3).await;
                    if !player.get_carried_items().has_catalog_id_2(ItemId::STAFF_OF_IBAN.id(), &Optional::<Option<bool>>::empty()) && !player.get_carried_items().has_catalog_id_2(ItemId::STAFF_OF_IBAN_BROKEN.id(), &Optional::<Option<bool>>::empty()) {
                        player.message(&s("and find a staff of iban"));
                        Functions::give(player, ItemId::STAFF_OF_IBAN_BROKEN.id(), 1);
                    } else {
                        player.message(&s("but find nothing"));
                    }
                } else {
                    Functions::addobject(ItemId::ROBE_OF_ZAMORAK_TOP.id(), 1, player.get_x(), player.get_y(), player);
                    Functions::addobject(ItemId::ROBE_OF_ZAMORAK_BOTTOM.id(), 1, player.get_x(), player.get_y(), player);
                }
            }
        })
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::say_3(player, n, &arr!([s("hi")])).await;
            if !player.get_carried_items().get_equipment().has_equipped(ItemId::ROBE_OF_ZAMORAK_TOP.id()) || !player.get_carried_items().get_equipment().has_equipped(ItemId::ROBE_OF_ZAMORAK_BOTTOM.id()) {
                Functions::npcsay(player, n, &arr!([s("an imposter....die scum")])).await;
                n.start_combat(player);
            } else {
                let selected: i32 = DataConversions::get_random().below(4);
                if selected == 0 {
                } else if selected == 1 {
                    Functions::npcsay(player, n, &arr!([s("hail the great one, my lord iban"), s("i die for you again and again")])).await;
                    Functions::say_3(player, n, &arr!([s("is that possible?")])).await;
                    Functions::npcsay(player, n, &arr!([s("under iban anything is possible"), s("death is only the beginning")])).await;
                } else if selected == 2 {
                    Functions::npcsay(player, n, &arr!([s("som molica aniul demonte")])).await;
                    Functions::say_3(player, n, &arr!([s("pardon")])).await;
                    Functions::npcsay(player, n, &arr!([s("som molica aniul demonte")])).await;
                } else if selected == 3 {
                    Functions::npcsay(player, n, &arr!([s("iban is our father, our guide"), s("soon he will rule all life")])).await;
                }
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::IBAN_DISCIPLE.id();
    }
}
