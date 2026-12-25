// Translated from com.openrsc.server.plugins.authentic.quests.members.undergroundpass.npcs.UndergroundPassDemons by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub UndergroundPassDemons(UndergroundPassDemonsFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.undergroundpass.npcs.UndergroundPassDemons" [KillNpcTrigger] {
    }
    methods {
        KILL_NPC_TRIGGER_BLOCK_KILL_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| UndergroundPassDemons::of(this).block_kill_npc(player, n);
        KILL_NPC_TRIGGER_ON_KILL_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| UndergroundPassDemons::of(this).on_kill_npc(player, n);
    }
}

impl UndergroundPassDemons {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_kill_npc(&self, player: &Player, n: &Npc) -> bool {
        return Functions::in_array_object_objects(&n.get_id().obj(), &arr!([NpcId::OTHAINIAN.id().obj(), NpcId::DOOMION.id().obj(), NpcId::HOLTHION.id().obj()]));
    }
    pub fn on_kill_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if Functions::in_array_object_objects(&n.get_id().obj(), &arr!([NpcId::OTHAINIAN.id().obj(), NpcId::DOOMION.id().obj(), NpcId::HOLTHION.id().obj()])) {
                if !player.get_cache().has_key(&s("doll_of_iban")) && player.get_quest_stage(ServerConstantsQuests::UNDERGROUND_PASS) != 6 {
                    player.message(&s("the demon slumps to the floor"));
                    self.teleport_player(player, n);
                } else {
                    self.teleport_player(player, n);
                    Functions::mes(&arr!([s("the demon slumps to the floor")]));
                    Functions::delay_1(3).await;
                    if !player.get_carried_items().has_catalog_id_2(n.get_id() + 364, &Optional::<Option<bool>>::empty()) {
                        player.message(&s("around it's neck you find a strange looking amulet"));
                        Functions::give(player, n.get_id() + 364, 1);
                    }
                }
            }
        })
    }
    pub fn teleport_player(&self, player: &Player, n: &Npc) {
        if n.get_id() == NpcId::OTHAINIAN.id() {
            player.teleport(796, 3541);
        } else if n.get_id() == NpcId::DOOMION.id() {
            player.teleport(807, 3541);
        } else if n.get_id() == NpcId::HOLTHION.id() {
            player.teleport(807, 3528);
        }
    }
}
