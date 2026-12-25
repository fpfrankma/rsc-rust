// Translated from com.openrsc.server.plugins.triggers.AttackPlayerTrigger by tools/translate. Do not edit.

use crate::prelude::*;

interface! { pub AttackPlayerTrigger "com.openrsc.server.plugins.triggers.AttackPlayerTrigger" [] }

impl AttackPlayerTrigger {
    pub fn on_attack_player<'a>(&'a self, player: &'a Player, affectedmob: &'a Player) -> Later<'a, ()> {
        match self.find::<for<'b> fn(&'b Obj, &'b Player, &'b Player) -> Later<'b, ()>>(ATTACK_PLAYER_TRIGGER_ON_ATTACK_PLAYER) {
            Some(found) => found(self.obj_ref(), player, affectedmob),
            None => missing("plugins.triggers.AttackPlayerTrigger.onAttackPlayer(com.openrsc.server.model.entity.player.Player,com.openrsc.server.model.entity.player.Player)"),
        }
    }
    pub fn block_attack_player(&self, player: &Player, affectedmob: &Player) -> bool {
        match self.find::<fn(&Obj, &Player, &Player) -> bool>(ATTACK_PLAYER_TRIGGER_BLOCK_ATTACK_PLAYER) {
            Some(found) => found(self.obj_ref(), player, affectedmob),
            None => missing("plugins.triggers.AttackPlayerTrigger.blockAttackPlayer(com.openrsc.server.model.entity.player.Player,com.openrsc.server.model.entity.player.Player)"),
        }
    }
}
