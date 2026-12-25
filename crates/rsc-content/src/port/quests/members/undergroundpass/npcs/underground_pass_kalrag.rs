// Translated from com.openrsc.server.plugins.authentic.quests.members.undergroundpass.npcs.UndergroundPassKalrag by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub UndergroundPassKalrag(UndergroundPassKalragFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.undergroundpass.npcs.UndergroundPassKalrag" [KillNpcTrigger] {
    }
    methods {
        KILL_NPC_TRIGGER_BLOCK_KILL_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| UndergroundPassKalrag::of(this).block_kill_npc(player, n);
        KILL_NPC_TRIGGER_ON_KILL_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| UndergroundPassKalrag::of(this).on_kill_npc(player, n);
    }
}

impl UndergroundPassKalrag {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_kill_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::KALRAG.id();
    }
    pub fn on_kill_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::KALRAG.id() {
                Functions::mes(&arr!([s("kalrag slumps to the floor")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("poison flows from the corpse over the soil")]));
                Functions::delay_1(3).await;
                if !player.get_cache().has_key(&s("poison_on_doll")) && player.get_quest_stage(ServerConstantsQuests::UNDERGROUND_PASS) == 6 {
                    if player.get_carried_items().has_catalog_id_2(ItemId::A_DOLL_OF_IBAN.id(), &Optional::of(&Some(false))) {
                        Functions::mes(&arr!([s("you smear the doll of iban in the poisoned blood")]));
                        Functions::delay_1(3).await;
                        player.message(&s("it smells horrific"));
                        player.get_cache().store(&s("poison_on_doll"), Some(true));
                    } else {
                        Functions::mes(&arr!([s("it quikly seeps away into the earth")]));
                        Functions::delay_1(3).await;
                        player.message(&s("you dare not collect any without ibans doll"));
                    }
                }
            }
        })
    }
}
