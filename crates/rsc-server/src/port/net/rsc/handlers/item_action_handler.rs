// Translated from com.openrsc.server.net.rsc.handlers.ItemActionHandler by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub ItemActionHandler(ItemActionHandlerFields): Obj, "com.openrsc.server.net.rsc.handlers.ItemActionHandler" [PayloadProcessor] {
    }
    methods {
        PAYLOAD_PROCESSOR_PROCESS_ABSTRACTSTRUCT_PLAYER: fn(&Obj, &AbstractStruct, &Player) = |this, payload, player| ItemActionHandler::of(this).process_abstractstruct_player(&payload.cast(), player);
    }
}

impl ItemActionHandler {
    pub fn process_abstractstruct_player(&self, payload: &ItemCommandStruct, player: &Player) {
        let mut idx: i32 = payload.f().index.get();
        let mut amount: i32 = 1;
        let mut command_index: i32 = 0;
        if player.is_null() || player.get_carried_items().get_inventory().is_null() {
            return;
        }
        if idx < -1 {
            player.set_suspicious_player(true, &s("item idx < -1"));
            return;
        }
        if idx >= player.get_carried_items().get_inventory().size() {
            return;
        }
        let mut tempitem: Item = null();
        tempitem = player.get_carried_items().get_inventory().get(idx);
        if tempitem.is_null() || tempitem.get_catalog_id() == ItemId::NOTHING.id() {
            return;
        }
        let item: Item = if amount > 1 { Item::new_int_int(tempitem.get_catalog_id(), amount) } else { tempitem.clone() };
        if item.is_null() || item.get_def(&player.get_world()).get_command().is_null() || command_index < 0 || command_index >= item.get_def(&player.get_world()).get_command().len() {
            player.set_suspicious_player(true, &s("item action item null or null item def"));
            return;
        }
        if item.get_def(&player.get_world()).is_members_only() && !player.get_config().f().member_world.get() {
            player.message(&s("You need to be a member to use this object"));
            return;
        }
        if player.in_combat() {
            player.message(&s("You can't do that whilst you are fighting"));
            return;
        }
        if player.is_busy() {
            return;
        }
        player.reset_all_2(false, false);
        let walk_to_action: WalkToAction = player.get_walk_to_action();
        if !walk_to_action.is_null() {
            walk_to_action.finish_execution();
            player.set_walk_to_action(&null());
        }
        let command: Str = item.get_def(&player.get_world()).get_command().at(command_index);
        player.get_world().get_server().get_plugin_handler().up::<IPluginHandler>().handle_plugin_3(OpInvTrigger::CLASS, player, &arr!([player.obj(), idx.obj(), item.obj(), command.obj()]));
    }
}
