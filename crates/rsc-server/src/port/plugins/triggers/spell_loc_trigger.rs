// Translated from com.openrsc.server.plugins.triggers.SpellLocTrigger by tools/translate. Do not edit.

use crate::prelude::*;

interface! { pub SpellLocTrigger "com.openrsc.server.plugins.triggers.SpellLocTrigger" [] }

impl SpellLocTrigger {
    pub fn on_spell_loc<'a>(&'a self, player: &'a Player, game_object: &'a GameObject, spell: &'a SpellDef) -> Later<'a, ()> {
        match self.find::<for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b SpellDef) -> Later<'b, ()>>(SPELL_LOC_TRIGGER_ON_SPELL_LOC) {
            Some(found) => found(self.obj_ref(), player, game_object, spell),
            None => missing("plugins.triggers.SpellLocTrigger.onSpellLoc(com.openrsc.server.model.entity.player.Player,com.openrsc.server.model.entity.GameObject,com.openrsc.server.external.SpellDef)"),
        }
    }
    pub fn block_spell_loc(&self, player: &Player, game_object: &GameObject, spell: &SpellDef) -> bool {
        match self.find::<fn(&Obj, &Player, &GameObject, &SpellDef) -> bool>(SPELL_LOC_TRIGGER_BLOCK_SPELL_LOC) {
            Some(found) => found(self.obj_ref(), player, game_object, spell),
            None => missing("plugins.triggers.SpellLocTrigger.blockSpellLoc(com.openrsc.server.model.entity.player.Player,com.openrsc.server.model.entity.GameObject,com.openrsc.server.external.SpellDef)"),
        }
    }
}
