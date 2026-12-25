// Translated from com.openrsc.server.plugins.shared.MagePlayer by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub MagePlayer(MagePlayerFields): Obj, "com.openrsc.server.plugins.shared.MagePlayer" [SpellPlayerTrigger] {
    }
    methods {
        SPELL_PLAYER_TRIGGER_ON_SPELL_PLAYER: for<'b> fn(&'b Obj, &'b Player, &'b Player, Spells) -> Later<'b, ()> = |this, player, affected_player, spell_enum| MagePlayer::of(this).on_spell_player(player, affected_player, spell_enum);
        SPELL_PLAYER_TRIGGER_BLOCK_SPELL_PLAYER: fn(&Obj, &Player, &Player, Spells) -> bool = |this, player, affected_player, spell_enum| MagePlayer::of(this).block_spell_player(player, affected_player, spell_enum);
    }
}

impl MagePlayer {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn on_spell_player<'a>(&'a self, player: &'a Player, affected_player: &'a Player, spell_enum: Spells) -> Later<'a, ()> {
        Box::pin(async move {
        })
    }
    pub fn block_spell_player(&self, player: &Player, affected_player: &Player, spell_enum: Spells) -> bool {
        return AttackPlayer::attack_prevented(player, affected_player);
    }
}
