// Translated from com.openrsc.server.plugins.authentic.npcs.yanille.HeadWizard by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub HeadWizard(HeadWizardFields): Obj, "com.openrsc.server.plugins.authentic.npcs.yanille.HeadWizard" [TalkNpcTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| HeadWizard::of(this).on_talk_npc(player, n);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| HeadWizard::of(this).block_talk_npc(player, n);
    }
}

impl HeadWizard {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return false;
    }
}
