// Translated from com.openrsc.server.plugins.authentic.misc.MagicalPool by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub MagicalPool(MagicalPoolFields): Obj, "com.openrsc.server.plugins.authentic.misc.MagicalPool" [OpLocTrigger] {
    }
    methods {
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| MagicalPool::of(this).block_op_loc(player, obj, command);
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, command| MagicalPool::of(this).on_op_loc(player, obj, command);
    }
}

impl MagicalPool {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        return obj.get_id() == 1166 || obj.get_id() == 1155;
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == 1155 {
                if player.get_cache().has_key(&s("mage_arena")) && player.get_cache().get_int(&s("mage_arena")) >= 2 {
                    Functions::teleport(player, 471, 3385);
                    player.message(&s("you are teleported further under ground"));
                } else {
                    Functions::mes(&arr!([s("you step into the pool")]));
                    Functions::delay_1(2).await;
                    Functions::mes(&arr!([s("you wet your boots")]));
                    Functions::delay_1(2).await;
                }
            }
            if obj.get_id() == 1166 {
                Functions::mes(&arr!([s("you step into the sparkling water")]));
                Functions::delay_1(2).await;
                Functions::mes(&arr!([s("you feel energy rush through your veins")]));
                Functions::delay_1(2).await;
                Functions::teleport(player, 447, 3373);
                player.message(&s("you are teleported to kolodions cave"));
            }
        })
    }
}
