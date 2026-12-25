// Translated from com.openrsc.server.plugins.triggers.CatGrowthTrigger by tools/translate. Do not edit.

use crate::prelude::*;

interface! { pub CatGrowthTrigger "com.openrsc.server.plugins.triggers.CatGrowthTrigger" [] }

impl CatGrowthTrigger {
    pub fn on_cat_growth<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        match self.find::<for<'b> fn(&'b Obj, &'b Player) -> Later<'b, ()>>(CAT_GROWTH_TRIGGER_ON_CAT_GROWTH) {
            Some(found) => found(self.obj_ref(), player),
            None => missing("plugins.triggers.CatGrowthTrigger.onCatGrowth(com.openrsc.server.model.entity.player.Player)"),
        }
    }
    pub fn block_cat_growth(&self, player: &Player) -> bool {
        match self.find::<fn(&Obj, &Player) -> bool>(CAT_GROWTH_TRIGGER_BLOCK_CAT_GROWTH) {
            Some(found) => found(self.obj_ref(), player),
            None => missing("plugins.triggers.CatGrowthTrigger.blockCatGrowth(com.openrsc.server.model.entity.player.Player)"),
        }
    }
}
