// Translated from com.openrsc.server.plugins.authentic.minigames.fishingtrawler.FillHole by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub FillHole(FillHoleFields): Obj, "com.openrsc.server.plugins.authentic.minigames.fishingtrawler.FillHole" [OpLocTrigger] {
    }
    methods {
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, command| FillHole::of(this).on_op_loc(player, obj, command);
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| FillHole::of(this).block_op_loc(player, obj, command);
    }
}

impl FillHole {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if player.get_carried_items().remove(&Item::new(ItemId::SWAMP_PASTE.id())) != -1 {
                Functions::delloc(obj);
                player.message(&s("you fill the hole with swamp paste"));
            } else {
                player.message(&s("you'll need some swamp paste to fill that"));
            }
            Functions::delay().await;
        })
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        return obj.get_id() == 1077 || obj.get_id() == 1071;
    }
}
