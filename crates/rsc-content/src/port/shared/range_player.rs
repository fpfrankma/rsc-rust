// Translated from com.openrsc.server.plugins.shared.RangePlayer by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub RangePlayer(RangePlayerFields): Obj, "com.openrsc.server.plugins.shared.RangePlayer" [PlayerRangePlayerTrigger] {
    }
    methods {
        PLAYER_RANGE_PLAYER_TRIGGER_ON_PLAYER_RANGE_PLAYER: for<'b> fn(&'b Obj, &'b Player, &'b Player) -> Later<'b, ()> = |this, player, affected_mob| RangePlayer::of(this).on_player_range_player(player, affected_mob);
        PLAYER_RANGE_PLAYER_TRIGGER_BLOCK_PLAYER_RANGE_PLAYER: fn(&Obj, &Player, &Player) -> bool = |this, player, affected_mob| RangePlayer::of(this).block_player_range_player(player, affected_mob);
    }
}

impl RangePlayer {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn on_player_range_player<'a>(&'a self, player: &'a Player, affected_mob: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
        })
    }
    pub fn block_player_range_player(&self, player: &Player, affected_mob: &Player) -> bool {
        return AttackPlayer::attack_prevented(player, affected_mob);
    }
}
