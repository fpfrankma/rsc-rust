// Translated from com.openrsc.server.plugins.authentic.npcs.grandtree.Brimstail by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Brimstail(BrimstailFields): Obj, "com.openrsc.server.plugins.authentic.npcs.grandtree.Brimstail" [TalkNpcTrigger, OpLocTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| Brimstail::of(this).block_talk_npc(player, n);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| Brimstail::of(this).on_talk_npc(player, n);
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| Brimstail::of(this).block_op_loc(player, obj, command);
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, command| Brimstail::of(this).on_op_loc(player, obj, command);
    }
}

impl Brimstail {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::BRIMSTAIL.id();
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::say(player, &s("Hello")).await;
            Functions::delay_1(3).await;
            player.message(&s("The gnome is chanting"));
            Functions::delay_1(3).await;
            player.message(&s("he does not respond"));
        })
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        return obj.get_id() == 667;
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            player.message(&s("you enter the cave"));
            Functions::delay_1(3).await;
            player.message(&s("it leads to a ladder"));
            Functions::delay_1(3).await;
            player.message(&s("you climb down"));
            player.teleport_3(730, 3334, false);
        })
    }
}
