// Translated from com.openrsc.server.net.rsc.handlers.ItemUseOnItem by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub ItemUseOnItem(ItemUseOnItemFields): Obj, "com.openrsc.server.net.rsc.handlers.ItemUseOnItem" [PayloadProcessor] {
    }
    methods {
        PAYLOAD_PROCESSOR_PROCESS_ABSTRACTSTRUCT_PLAYER: fn(&Obj, &AbstractStruct, &Player) = |this, payload, player| ItemUseOnItem::of(this).process_abstractstruct_player(&payload.cast(), player);
    }
}

impl ItemUseOnItem {
    pub fn process_abstractstruct_player(&self, payload: &ItemOnItemStruct, player: &Player) {
        if player.in_combat() {
            player.message(&s("You can't do that whilst you are fighting"));
            return;
        }
        if player.get_duel().is_dueling() {
            return;
        }
        if player.is_busy() {
            player.reset_path();
            return;
        }
        player.reset_all();
        let item_index1: i32 = payload.f().slot_index1.get();
        let item_index2: i32 = payload.f().slot_index2.get();
        let item1: Item = player.get_carried_items().get_inventory().get(item_index1);
        let item2: Item = player.get_carried_items().get_inventory().get(item_index2);
        if item1.is_null() || item2.is_null() {
            player.set_suspicious_player(true, &s("use item on item has null item1 or item2"));
            return;
        }
        if item_index1 == item_index2 {
            player.message(&s("Nothing interesting happens"));
            return;
        }
        if item1.get_noted() || item2.get_noted() {
            player.message(&s("Nothing interesting happens"));
            return;
        }
        if item1.get_def(&player.get_world()).is_members_only() || item2.get_def(&player.get_world()).is_members_only() {
            if !player.get_config().f().member_world.get() {
                player.send_member_error_message();
                return;
            }
        }
        player.get_world().get_server().get_plugin_handler().up::<IPluginHandler>().handle_plugin_3(UseInvTrigger::CLASS, player, &arr!([player.obj(), item_index1.obj(), item1.obj(), item2.obj()]));
    }
}
