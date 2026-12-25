// Translated from com.openrsc.server.plugins.authentic.misc.DeadTree by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub DeadTree(DeadTreeFields): Obj, "com.openrsc.server.plugins.authentic.misc.DeadTree" [OpLocTrigger] {
    }
    methods {
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| DeadTree::of(this).block_op_loc(player, obj, command);
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, command| DeadTree::of(this).on_op_loc(player, obj, command);
    }
}

impl DeadTree {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        return obj.get_id() == 88;
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            player.message(&s("The tree seems to lash out at you!"));
            Functions::delay().await;
            player.damage(((player.get_skills().get_level(Skill::HITS().get().id().unwrap()) as f64) * 0.2) as i32);
            player.message(&s("You are badly scratched by the tree"));
        })
    }
}
