// Translated from com.openrsc.server.plugins.authentic.minigames.fishingtrawler.ExitBarrel by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub ExitBarrel(ExitBarrelFields): Obj, "com.openrsc.server.plugins.authentic.minigames.fishingtrawler.ExitBarrel" [OpLocTrigger] {
    }
    methods {
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| ExitBarrel::of(this).block_op_loc(player, obj, command);
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, command| ExitBarrel::of(this).on_op_loc(player, obj, command);
    }
}

impl ExitBarrel {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        return obj.get_id() == 1070;
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::mes(&arr!([s("you climb onto the floating barrel")]));
            Functions::delay_1(3).await;
            Functions::mes(&arr!([s("and begin to kick your way to the shore")]));
            Functions::delay_1(3).await;
            Functions::mes(&arr!([s("you make it to the shore tired and weary")]));
            Functions::delay_1(3).await;
            player.teleport(550, 711);
            player.damage(3);
        })
    }
}
