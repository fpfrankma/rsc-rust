// Translated from com.openrsc.server.plugins.triggers.UseInvTrigger by tools/translate. Do not edit.

use crate::prelude::*;

interface! { pub UseInvTrigger "com.openrsc.server.plugins.triggers.UseInvTrigger" [] }

impl UseInvTrigger {
    pub fn on_use_inv<'a>(&'a self, player: &'a Player, inv_index: Option<i32>, item1: &'a Item, item2: &'a Item) -> Later<'a, ()> {
        match self.find::<for<'b> fn(&'b Obj, &'b Player, Option<i32>, &'b Item, &'b Item) -> Later<'b, ()>>(USE_INV_TRIGGER_ON_USE_INV) {
            Some(found) => found(self.obj_ref(), player, inv_index, item1, item2),
            None => missing("plugins.triggers.UseInvTrigger.onUseInv(com.openrsc.server.model.entity.player.Player,java.lang.Integer,com.openrsc.server.model.container.Item,com.openrsc.server.model.container.Item)"),
        }
    }
    pub fn block_use_inv(&self, player: &Player, inv_index: Option<i32>, item1: &Item, item2: &Item) -> bool {
        match self.find::<fn(&Obj, &Player, Option<i32>, &Item, &Item) -> bool>(USE_INV_TRIGGER_BLOCK_USE_INV) {
            Some(found) => found(self.obj_ref(), player, inv_index, item1, item2),
            None => missing("plugins.triggers.UseInvTrigger.blockUseInv(com.openrsc.server.model.entity.player.Player,java.lang.Integer,com.openrsc.server.model.container.Item,com.openrsc.server.model.container.Item)"),
        }
    }
}
