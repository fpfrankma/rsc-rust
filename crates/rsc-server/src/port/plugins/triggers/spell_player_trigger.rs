// Translated from com.openrsc.server.plugins.triggers.SpellPlayerTrigger by tools/translate. Do not edit.

use crate::prelude::*;

interface! { pub SpellPlayerTrigger "com.openrsc.server.plugins.triggers.SpellPlayerTrigger" [] }

impl SpellPlayerTrigger {
    pub fn on_spell_player<'a>(&'a self, player: &'a Player, affected_player: &'a Player, spell_enum: Spells) -> Later<'a, ()> {
        match self.find::<for<'b> fn(&'b Obj, &'b Player, &'b Player, Spells) -> Later<'b, ()>>(SPELL_PLAYER_TRIGGER_ON_SPELL_PLAYER) {
            Some(found) => found(self.obj_ref(), player, affected_player, spell_enum),
            None => missing("plugins.triggers.SpellPlayerTrigger.onSpellPlayer(com.openrsc.server.model.entity.player.Player,com.openrsc.server.model.entity.player.Player,com.openrsc.server.constants.Spells)"),
        }
    }
    pub fn block_spell_player(&self, player: &Player, affected_player: &Player, spell_enum: Spells) -> bool {
        match self.find::<fn(&Obj, &Player, &Player, Spells) -> bool>(SPELL_PLAYER_TRIGGER_BLOCK_SPELL_PLAYER) {
            Some(found) => found(self.obj_ref(), player, affected_player, spell_enum),
            None => missing("plugins.triggers.SpellPlayerTrigger.blockSpellPlayer(com.openrsc.server.model.entity.player.Player,com.openrsc.server.model.entity.player.Player,com.openrsc.server.constants.Spells)"),
        }
    }
}
