// Translated from com.openrsc.server.plugins.RuneScript by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub RuneScript(RuneScriptFields): Obj, "com.openrsc.server.plugins.RuneScript" [] {
    }
    methods {
    }
}

impl RuneScript {
    pub const BIG_VAR_MAX: i32 = 268435455;
    pub const VAR_MAX: i32 = 127;
    pub const VAR_MIN: i32 = 0;
    pub const FLOOR_OFFSET: i32 = 944;
    pub fn openshop(shop: &Shop) {
        let script_context: ScriptContext = PluginTask::get_context_plugin_task().get_script_context();
        if script_context.is_null() {
            return;
        }
        let player: Player = script_context.get_context_player();
        if player.is_null() {
            return;
        }
        player.set_accessing_shop(shop);
        ActionSender::show_shop(&player, shop);
    }
    pub fn delay<'a>() -> Later<'a, ()> {
        Box::pin(async move {
            RuneScript::delay_1(1).await;
        })
    }
    pub fn delay_1<'a>(ticks: i32) -> Later<'a, ()> {
        Box::pin(async move {
            let plugin_task: PluginTask = PluginTask::get_context_plugin_task();
            if plugin_task.is_null() {
                return;
            }
            plugin_task.pause(ticks).await;
        })
    }
    pub fn mes(messages: &Array<Str>) {
        let script_context: ScriptContext = PluginTask::get_context_plugin_task().get_script_context();
        if script_context.is_null() {
            return;
        }
        let player: Player = script_context.get_context_player();
        if player.is_null() {
            return;
        }
        for message in messages.each() {
            if !message.equals_ignore_case(&s("null")) {
                let npc: Npc = script_context.get_interacting_npc();
                if !npc.is_null() {
                    if npc.is_removed() {
                        player.set_busy(false);
                        return;
                    }
                }
                player.message(&message);
            }
        }
    }
    pub fn say<'a>(messages: &'a Array<Str>) -> Later<'a, ()> {
        Box::pin(async move {
            let script_context: ScriptContext = PluginTask::get_context_plugin_task().get_script_context();
            if script_context.is_null() {
                return;
            }
            let player: Player = script_context.get_context_player();
            if player.is_null() {
                return;
            }
            let npc: Npc = script_context.get_interacting_npc();
            if !npc.is_null() && !player.in_combat() {
                let interaction: NpcInteraction = NpcInteraction::NPC_TALK_TO;
                NpcInteraction::set_interactions(&npc, &player, interaction);
            }
            for message in messages.each() {
                if Functions::deliver_message(&player, &npc, &message) {
                    return;
                }
                RuneScript::delay_1(Functions::normalize_ticks(Functions::calc_delay(&message), 640)).await;
            }
        })
    }
    pub fn multi<'a>(options: &'a Array<Str>) -> Later<'a, i32> {
        Box::pin(async move {
            return RuneScript::multi_2(true, options).await;
        })
    }
    pub fn multi_2<'a>(send_to_client: bool, options: &'a Array<Str>) -> Later<'a, i32> {
        Box::pin(async move {
            let script_context: ScriptContext = PluginTask::get_context_plugin_task().get_script_context();
            if script_context.is_null() {
                return -1;
            }
            let player: Player = script_context.get_context_player();
            if player.is_null() {
                return -1;
            }
            let npc: Npc = script_context.get_interacting_npc();
            let start: i64 = System::current_time_millis();
            if !npc.is_null() {
                if npc.is_removed() {
                    player.reset_menu_handler();
                    return -1;
                } else {
                    if !player.in_combat() {
                        let interaction: NpcInteraction = NpcInteraction::NPC_TALK_TO;
                        NpcInteraction::set_interactions(&npc, &player, interaction);
                    }
                    npc.set_multi_timeout(start);
                    npc.set_player_wants_npc(false);
                }
            }
            player.set_menu_handler(&MenuOptionListener::new(options));
            ActionSender::send_menu(&player, options);
            while !player.check_under_attack() {
                if !npc.is_null() && (npc.get_multi_timeout() == -1 || npc.get_multi_timeout() > start) {
                    player.reset_menu_handler();
                    return -1;
                }
                if player.get_option() != -1 {
                    if !npc.is_null() && !options.at(player.get_option()).is_null() {
                        if send_to_client {
                            RuneScript::say(&arr!([options.at(player.get_option())])).await;
                        }
                    }
                    return player.get_option();
                } else if Functions::multi_menu_needs_cancel(start, &player, &npc) {
                    player.reset_menu_handler();
                    return -1;
                }
                RuneScript::delay().await;
            }
            player.release_under_attack();
            return -1;
        })
    }
    pub fn changeleveldown() {
        let script_context: ScriptContext = PluginTask::get_context_plugin_task().get_script_context();
        if script_context.is_null() {
            return;
        }
        let player: Player = script_context.get_context_player();
        if player.is_null() {
            return;
        }
        let new_y: i32 = Formulae::get_new_y(player.get_y(), false);
        if new_y < 0 {
            return;
        }
        player.teleport(player.get_x(), new_y);
    }
    pub fn ifvar(variable: &Str, value: i32) -> bool {
        let script_context: ScriptContext = PluginTask::get_context_plugin_task().get_script_context();
        if script_context.is_null() {
            return false;
        }
        let player: Player = script_context.get_context_player();
        if player.is_null() {
            return false;
        }
        let is_var: bool = player.get_cache().get_int(variable) == value;
        script_context.set_execution_flag(Some(is_var));
        return is_var;
    }
    pub fn setvar(variable: &Str, value: i32) {
        let script_context: ScriptContext = PluginTask::get_context_plugin_task().get_script_context();
        if script_context.is_null() {
            return;
        }
        let player: Player = script_context.get_context_player();
        if player.is_null() {
            return;
        }
        if value < RuneScript::VAR_MIN || value > RuneScript::VAR_MAX {
            throw(Throwable::new("IllegalArgumentException", &Str::format(&s("Value must be %d-%d"), &arr!([RuneScript::VAR_MIN.obj(), RuneScript::VAR_MAX.obj()])).obj().text()));
        }
        player.get_cache().set(variable, value);
    }
    pub fn give(object: i32, count: i32) {
        let script_context: ScriptContext = PluginTask::get_context_plugin_task().get_script_context();
        if script_context.is_null() {
            return;
        }
        let player: Player = script_context.get_context_player();
        if player.is_null() {
            return;
        }
        let item: Item = Item::new_int_int(object, count);
        if !item.get_def(&player.get_world()).is_stackable() && count > 1 {
            for i in 0..count {
                player.get_carried_items().get_inventory().add(&Item::new_int_int(object, 1));
            }
        } else {
            player.get_carried_items().get_inventory().add(&item);
        }
    }
    pub fn remove(object: i32, count: i32) {
        let script_context: ScriptContext = PluginTask::get_context_plugin_task().get_script_context();
        if script_context.is_null() {
            return;
        }
        let player: Player = script_context.get_context_player();
        if player.is_null() {
            return;
        }
        let item_to_remove: Item = Item::new_int_int(object, count);
        if item_to_remove.get_def(&player.get_world()).is_stackable() {
            player.get_carried_items().remove(&item_to_remove);
        } else {
            for i in 0..count {
                player.get_carried_items().remove(&Item::new(object));
            }
        }
    }
    pub fn ifheld(object: i32, count: i32) -> bool {
        let script_context: ScriptContext = PluginTask::get_context_plugin_task().get_script_context();
        if script_context.is_null() {
            return false;
        }
        let player: Player = script_context.get_context_player();
        if player.is_null() {
            return false;
        }
        let is_held: bool = player.get_carried_items().get_inventory().count_id(object) >= count;
        script_context.set_execution_flag(Some(is_held));
        return is_held;
    }
    pub fn npcsay<'a>(messages: &'a Array<Str>) -> Later<'a, ()> {
        Box::pin(async move {
            let script_context: ScriptContext = PluginTask::get_context_plugin_task().get_script_context();
            if script_context.is_null() {
                return;
            }
            let player: Player = script_context.get_context_player();
            if player.is_null() {
                return;
            }
            let npc: Npc = script_context.get_interacting_npc();
            if !npc.is_null() && !player.in_combat() {
                let interaction: NpcInteraction = NpcInteraction::NPC_TALK_TO;
                NpcInteraction::set_interactions(&npc, &player, interaction);
            }
            for message in messages.each() {
                if !message.equals_ignore_case(&s("null")) {
                    if !npc.is_null() {
                        if npc.is_removed() {
                            return;
                        }
                        npc.get_update_flags().set_chat_message(&ChatMessage::new_mob_string_mob(&npc, &message, &player));
                    }
                }
                RuneScript::delay_1(Functions::normalize_ticks(Functions::calc_delay(&message), 640)).await;
            }
        })
    }
}
