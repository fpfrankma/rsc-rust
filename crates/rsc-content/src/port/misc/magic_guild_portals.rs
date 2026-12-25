// Translated from com.openrsc.server.plugins.authentic.misc.MagicGuildPortals by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub MagicGuildPortals(MagicGuildPortalsFields): Obj, "com.openrsc.server.plugins.authentic.misc.MagicGuildPortals" [OpBoundTrigger] {
    }
    methods {
        OP_BOUND_TRIGGER_BLOCK_OP_BOUND: fn(&Obj, &Player, &GameObject, Option<i32>) -> bool = |this, player, obj, click| MagicGuildPortals::of(this).block_op_bound(player, obj, click);
        OP_BOUND_TRIGGER_ON_OP_BOUND: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, Option<i32>) -> Later<'b, ()> = |this, player, obj, click| MagicGuildPortals::of(this).on_op_bound(player, obj, click);
    }
}

impl MagicGuildPortals {
    #[allow(non_snake_case)]
    pub fn MAGIC_PORTALS() -> &'static Field<Array<i32>> {
        static_field!(Array<i32> = arr!([147, 148, 149]))
    }
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_op_bound(&self, player: &Player, obj: &GameObject, click: Option<i32>) -> bool {
        return Functions::in_array(obj.get_id(), &MagicGuildPortals::MAGIC_PORTALS().get());
    }
    pub fn on_op_bound<'a>(&'a self, player: &'a Player, obj: &'a GameObject, click: Option<i32>) -> Later<'a, ()> {
        Box::pin(async move {
            if Functions::in_array(obj.get_id(), &MagicGuildPortals::MAGIC_PORTALS().get()) {
                player.player_server_message(MessageType::QUEST, &s("you enter the magic portal"));
                if obj.get_id() == MagicGuildPortals::MAGIC_PORTALS().get().at(0) {
                    player.teleport(212, 695);
                } else if obj.get_id() == MagicGuildPortals::MAGIC_PORTALS().get().at(1) {
                    player.teleport(511, 1452);
                } else if obj.get_id() == MagicGuildPortals::MAGIC_PORTALS().get().at(2) {
                    player.teleport(362, 1515);
                }
                Functions::delay().await;
                Functions::display_teleport_bubble(player, player.get_x(), player.get_y(), false);
            }
        })
    }
}
