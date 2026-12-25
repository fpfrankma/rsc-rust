// Translated from com.openrsc.server.plugins.triggers.WineFermentTrigger by tools/translate. Do not edit.

use crate::prelude::*;

interface! { pub WineFermentTrigger "com.openrsc.server.plugins.triggers.WineFermentTrigger" [] }

impl WineFermentTrigger {
    pub fn on_wine_ferment<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        match self.find::<for<'b> fn(&'b Obj, &'b Player) -> Later<'b, ()>>(WINE_FERMENT_TRIGGER_ON_WINE_FERMENT) {
            Some(found) => found(self.obj_ref(), player),
            None => missing("plugins.triggers.WineFermentTrigger.onWineFerment(com.openrsc.server.model.entity.player.Player)"),
        }
    }
    pub fn block_wine_ferment(&self, player: &Player) -> bool {
        match self.find::<fn(&Obj, &Player) -> bool>(WINE_FERMENT_TRIGGER_BLOCK_WINE_FERMENT) {
            Some(found) => found(self.obj_ref(), player),
            None => missing("plugins.triggers.WineFermentTrigger.blockWineFerment(com.openrsc.server.model.entity.player.Player)"),
        }
    }
}
