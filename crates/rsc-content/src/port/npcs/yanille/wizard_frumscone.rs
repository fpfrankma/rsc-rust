// Translated from com.openrsc.server.plugins.authentic.npcs.yanille.WizardFrumscone by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub WizardFrumscone(WizardFrumsconeFields): Obj, "com.openrsc.server.plugins.authentic.npcs.yanille.WizardFrumscone" [TalkNpcTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| WizardFrumscone::of(this).block_talk_npc(player, n);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| WizardFrumscone::of(this).on_talk_npc(player, n);
    }
}

impl WizardFrumscone {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::WIZARD_FRUMSCONE.id();
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::WIZARD_FRUMSCONE.id() {
                Functions::npcsay(player, n, &arr!([s("Do you like my magic zombies"), s("Feel free to kill them"), s("Theres plenty more where these came from")])).await;
            }
        })
    }
}
