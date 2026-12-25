// Translated from com.openrsc.server.plugins.shared.EscapeNpc by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub EscapeNpc(EscapeNpcFields): Obj, "com.openrsc.server.plugins.shared.EscapeNpc" [EscapeNpcTrigger] {
    }
    methods {
        ESCAPE_NPC_TRIGGER_ON_ESCAPE_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, npc| EscapeNpc::of(this).on_escape_npc(player, npc);
        ESCAPE_NPC_TRIGGER_BLOCK_ESCAPE_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, npc| EscapeNpc::of(this).block_escape_npc(player, npc);
    }
}

impl EscapeNpc {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn on_escape_npc<'a>(&'a self, player: &'a Player, npc: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
        })
    }
    pub fn block_escape_npc(&self, player: &Player, npc: &Npc) -> bool {
        return false;
    }
}
