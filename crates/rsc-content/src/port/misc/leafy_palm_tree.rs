// Translated from com.openrsc.server.plugins.authentic.misc.LeafyPalmTree by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub LeafyPalmTree(LeafyPalmTreeFields): Obj, "com.openrsc.server.plugins.authentic.misc.LeafyPalmTree" [OpLocTrigger] {
    }
    methods {
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| LeafyPalmTree::of(this).block_op_loc(player, obj, command);
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, command| LeafyPalmTree::of(this).on_op_loc(player, obj, command);
    }
}

impl LeafyPalmTree {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        return obj.get_id() == 1176;
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == 1176 {
                Functions::mes(&arr!([s("You give the palm tree a good shake.")]));
                Functions::delay_1(2).await;
                Functions::mes(&arr!([s("A palm leaf falls down.")]));
                Functions::delay().await;
                Functions::addobject(ItemId::PALM_TREE_LEAF.id(), 1, obj.get_x(), obj.get_y(), player);
                Functions::changeloc_3(obj, 15000, 33);
            }
        })
    }
}
