// Translated from com.openrsc.server.plugins.triggers.SpellInvTrigger by tools/translate. Do not edit.

use crate::prelude::*;

interface! { pub SpellInvTrigger "com.openrsc.server.plugins.triggers.SpellInvTrigger" [] }

impl SpellInvTrigger {
    pub fn on_spell_inv<'a>(&'a self, player: &'a Player, inv_index: Option<i32>, item_id: Option<i32>, spell_enum: Spells) -> Later<'a, ()> {
        match self.find::<for<'b> fn(&'b Obj, &'b Player, Option<i32>, Option<i32>, Spells) -> Later<'b, ()>>(SPELL_INV_TRIGGER_ON_SPELL_INV) {
            Some(found) => found(self.obj_ref(), player, inv_index, item_id, spell_enum),
            None => missing("plugins.triggers.SpellInvTrigger.onSpellInv(com.openrsc.server.model.entity.player.Player,java.lang.Integer,java.lang.Integer,com.openrsc.server.constants.Spells)"),
        }
    }
    pub fn block_spell_inv(&self, player: &Player, inv_index: Option<i32>, item_id: Option<i32>, spell_enum: Spells) -> bool {
        match self.find::<fn(&Obj, &Player, Option<i32>, Option<i32>, Spells) -> bool>(SPELL_INV_TRIGGER_BLOCK_SPELL_INV) {
            Some(found) => found(self.obj_ref(), player, inv_index, item_id, spell_enum),
            None => missing("plugins.triggers.SpellInvTrigger.blockSpellInv(com.openrsc.server.model.entity.player.Player,java.lang.Integer,java.lang.Integer,com.openrsc.server.constants.Spells)"),
        }
    }
}
