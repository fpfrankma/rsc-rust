// Translated from com.openrsc.server.plugins.authentic.itemactions.ArravInvUseOnPlayer by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub ArravInvUseOnPlayer(ArravInvUseOnPlayerFields): Obj, "com.openrsc.server.plugins.authentic.itemactions.ArravInvUseOnPlayer" [UsePlayerTrigger] {
    }
    methods {
        USE_PLAYER_TRIGGER_BLOCK_USE_PLAYER: fn(&Obj, &Player, &Player, &Item) -> bool = |this, player, other_player, item| ArravInvUseOnPlayer::of(this).block_use_player(player, other_player, item);
        USE_PLAYER_TRIGGER_ON_USE_PLAYER: for<'b> fn(&'b Obj, &'b Player, &'b Player, &'b Item) -> Later<'b, ()> = |this, player, other_player, item| ArravInvUseOnPlayer::of(this).on_use_player(player, other_player, item);
    }
}

impl ArravInvUseOnPlayer {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_use_player(&self, player: &Player, other_player: &Player, item: &Item) -> bool {
        return false;
    }
    pub fn on_use_player<'a>(&'a self, player: &'a Player, other_player: &'a Player, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if item.get_catalog_id() == ItemId::MISCELLANEOUS_KEY.id() || item.get_catalog_id() == ItemId::CANDLESTICK.id() || item.get_catalog_id() == ItemId::CERTIFICATE.id() || item.get_catalog_id() == ItemId::BROKEN_SHIELD_ARRAV_1.id() || item.get_catalog_id() == ItemId::BROKEN_SHIELD_ARRAV_2.id() || item.get_catalog_id() == ItemId::PHOENIX_GANG_WEAPON_KEY.id() {
                if other_player.get_carried_items().get_inventory().full() {
                    player.message(&s("Other player doesn't have enough inventory space to receive the object"));
                    return;
                }
                player.reset_path();
                other_player.reset_path();
                player.get_carried_items().remove(&Item::new(item.get_catalog_id()));
                Functions::give(other_player, item.get_catalog_id(), 1);
                Functions::mes(&arr!([cat!("You give the ", item.get_def(&player.get_world()).get_name(), " to ", other_player.get_username())]));
                Functions::delay().await;
                other_player.message(&cat!(player.get_username(), " has given you a ", item.get_def(&player.get_world()).get_name()));
            }
        })
    }
}
