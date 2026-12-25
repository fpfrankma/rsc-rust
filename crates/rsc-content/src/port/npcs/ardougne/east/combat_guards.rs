// Translated from com.openrsc.server.plugins.authentic.npcs.ardougne.east.CombatGuards by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub CombatGuards(CombatGuardsFields): Obj, "com.openrsc.server.plugins.authentic.npcs.ardougne.east.CombatGuards" [TalkNpcTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| CombatGuards::of(this).block_talk_npc(player, n);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| CombatGuards::of(this).on_talk_npc(player, n);
    }
}

impl CombatGuards {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return Functions::in_array_object_objects(&n.get_id().obj(), &arr!([NpcId::GUARD_TRAINING_CAMP_OGRE.id().obj(), NpcId::GUARD_TRAINING_CAMP_DUMMY.id().obj()]));
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::GUARD_TRAINING_CAMP_DUMMY.id() {
                Functions::say_3(player, n, &arr!([s("hello")])).await;
                Functions::npcsay(player, n, &arr!([s("hello soldier")])).await;
                Functions::say_3(player, n, &arr!([s("i'm more of an adventurer really")])).await;
                Functions::npcsay(player, n, &arr!([s("in this day and age we're all soldiers"), s("no time to waste gassing - fight, fight, fight")])).await;
            } else if n.get_id() == NpcId::GUARD_TRAINING_CAMP_OGRE.id() {
                Functions::say_3(player, n, &arr!([s("hello")])).await;
                Functions::npcsay(player, n, &arr!([s("well hello brave warrior"), s("these ogres have been terrorising the area"), s("they've eaten four children last week alone")])).await;
                Functions::say_3(player, n, &arr!([s("brutes")])).await;
                Functions::npcsay(player, n, &arr!([s("so we decided to use them for target practice"), s("a fair punishment")])).await;
                Functions::say_3(player, n, &arr!([s("indeed")])).await;
            }
        })
    }
}
