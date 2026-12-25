// Translated from com.openrsc.server.plugins.Functions by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Functions(FunctionsFields): Obj, "com.openrsc.server.plugins.Functions" [] {
    }
    methods {
    }
}

impl Functions {
    pub const DEFAULT_TICK: i32 = 640;
    pub const ZERO_RESERVED: i32 = 2147483647;
    pub fn normalize_ticks(ticks: i32, tick_duration: i32) -> i32 {
        if tick_duration == Functions::DEFAULT_TICK {
            return ticks;
        }
        let tick_ratio: f64 = (Functions::DEFAULT_TICK as f64) / (tick_duration as f64);
        return f64::ceil(tick_ratio * (ticks as f64)) as i32;
    }
    pub fn thinkbubble(item: &Item) {
        let script_context: ScriptContext = PluginTask::get_context_plugin_task().get_script_context();
        if script_context.is_null() {
            return;
        }
        let player: Player = script_context.get_context_player();
        if player.is_null() {
            return;
        }
        let bubble: Bubble = Bubble::new(&player, item.get_catalog_id());
        let mut npc: Npc = null();
        if !({ let given: Npc = script_context.get_interacting_npc(); npc = given.clone(); given }).is_null() {
            player.face(&npc);
        }
        player.get_update_flags().set_action_bubble(&bubble);
    }
    pub fn delay<'a>() -> Later<'a, ()> {
        Box::pin(async move {
            Functions::delay_1(1).await;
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
    pub fn mes_2(npc: &Npc, messages: &Array<Str>) {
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
                player.player_server_message(MessageType::QUEST, &message);
            }
        }
    }
    pub fn mez(message_keys: &Array<Str>) {
        let script_context: ScriptContext = PluginTask::get_context_plugin_task().get_script_context();
        if script_context.is_null() {
            return;
        }
        let player: Player = script_context.get_context_player();
        if player.is_null() {
            return;
        }
        for message_key in message_keys.each() {
            if !message_key.equals_ignore_case(&s("null")) {
                let message: Str = player.get_mez(&message_key);
                let info_contained: Str = message.substring(1, 2);
                let mut message_content: Str = s("Cabbage");
                let mut color_string: Str = null();
                match info_contained.str() {
                    ";" => {
                        message_content = message.substring_from(2);
                    }
                    "@" => {
                        message_content = message.substring(2, message.length() - 5);
                        color_string = message.substring_from(message.length() - 5);
                    }
                    _ => {}
                }
                let mut message_type: MessageType = MessageType::GAME;
                let result2: Result<Flow<()>, Throwable> = attempt(|| {
                    message_type = MessageType::lookup(Integer::parse_int(&message.substring(0, 1)));
                    Flow::Next
                });
                match result2 {
                    Ok(Flow::Next) => {}
                    Ok(_) => unreachable!(),
                    Err(thrown) => {
                        if thrown.is_a("NumberFormatException") {
                            let ex = thrown;
                        } else { throw(thrown) }
                    }
                }
                if message_type.is_null() {
                    message_type = MessageType::GAME;
                }
                ActionSender::send_message_6(&player, &null(), message_type, &message_content, 0, &color_string);
            }
        }
    }
    pub fn say_3<'a>(player: &'a Player, npc: &'a Npc, messages: &'a Array<Str>) -> Later<'a, ()> {
        Box::pin(async move {
            let mut npc = npc.clone();
            let script_context: ScriptContext = PluginTask::get_context_plugin_task().get_script_context();
            if script_context.is_null() {
                return;
            }
            npc = if !npc.is_null() { npc.clone() } else { script_context.get_interacting_npc() };
            if !npc.is_null() && !player.in_combat() {
                let interaction: NpcInteraction = NpcInteraction::NPC_TALK_TO;
                NpcInteraction::set_interactions(&npc, player, interaction);
            }
            for message in messages.each() {
                if Functions::deliver_message(player, &npc, &message) {
                    return;
                }
                Functions::delay_1(Functions::normalize_ticks(Functions::calc_delay(&message), 640)).await;
            }
        })
    }
    pub fn deliver_message(player: &Player, npc: &Npc, message: &Str) -> bool {
        if !message.equals_ignore_case(&s("null")) {
            if !npc.is_null() {
                if npc.is_removed() {
                    player.set_busy(false);
                    return true;
                }
            }
            player.get_update_flags().set_chat_message(&ChatMessage::new_mob_string_mob(player, message, &(if npc.is_null() { player.up() } else { npc.up() })));
            player.get_update_flags().set_plugin_chat_message(true);
        }
        return false;
    }
    pub fn say<'a>(player: &'a Player, message: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            player.get_update_flags().set_chat_message(&ChatMessage::new_mob_string_mob(player, message, player));
            Functions::delay_1(Functions::normalize_ticks(Functions::calc_delay(message), 640)).await;
        })
    }
    pub fn multi<'a>(player: &'a Player, options: &'a Array<Str>) -> Later<'a, i32> {
        Box::pin(async move {
            return Functions::multi_4(player, &null(), true, options).await;
        })
    }
    pub fn multi_3<'a>(player: &'a Player, npc: &'a Npc, options: &'a Array<Str>) -> Later<'a, i32> {
        Box::pin(async move {
            return Functions::multi_4(player, npc, true, options).await;
        })
    }
    pub fn multi_4<'a>(player: &'a Player, npc: &'a Npc, send_to_client: bool, options: &'a Array<Str>) -> Later<'a, i32> {
        Box::pin(async move {
            let start: i64 = System::current_time_millis();
            if !npc.is_null() {
                if npc.is_removed() {
                    player.reset_menu_handler();
                    return -1;
                } else {
                    if !player.in_combat() {
                        let interaction: NpcInteraction = NpcInteraction::NPC_TALK_TO;
                        NpcInteraction::set_interactions(npc, player, interaction);
                    }
                    npc.set_multi_timeout(start);
                    npc.set_player_wants_npc(false);
                }
            }
            player.set_menu_handler(&MenuOptionListener::new(options));
            ActionSender::send_menu(player, options);
            while !player.check_under_attack() {
                if !npc.is_null() && (npc.get_multi_timeout() == -1 || npc.get_multi_timeout() > start) {
                    player.reset_menu_handler();
                    return -1;
                }
                if player.get_option() != -1 {
                    if !npc.is_null() && !options.at(player.get_option()).is_null() {
                        if send_to_client {
                            Functions::say_3(player, npc, &arr!([options.at(player.get_option())])).await;
                        }
                    }
                    return player.get_option();
                } else if Functions::multi_menu_needs_cancel(start, player, npc) {
                    player.reset_menu_handler();
                    return -1;
                }
                Functions::delay().await;
            }
            player.release_under_attack();
            return -1;
        })
    }
    pub fn multi_menu_needs_cancel(start: i64, player: &Player, npc: &Npc) -> bool {
        let current_time: i64 = System::current_time_millis();
        let tick: i32 = 640;
        let has_been_five_minutes: bool = current_time - start > (Functions::normalize_ticks(500, tick) as i64) * (tick as i64);
        return has_been_five_minutes || !npc.is_null() && npc.get_player_wants_npc() && System::current_time_millis() - start >= 20000_i64 || player.get_menu_handler().is_null();
    }
    pub fn addstat(player: &Player, stat_id: i32, constant: i32, percent: i32) {
        let max_stat: i32 = player.get_skills().get_max_stat(stat_id);
        let current_level: i32 = player.get_skills().get_level(stat_id);
        let max_boost: i32 = max_stat + constant + ((((max_stat * percent) as f64) / 100.0) as i32);
        let mut new_level: i32 = current_level + constant + ((((current_level * percent) as f64) / 100.0) as i32);
        if new_level > max_boost {
            new_level = max_boost;
        }
        player.get_skills().set_level_4(stat_id, new_level, true, false);
    }
    pub fn substat(player: &Player, stat_id: i32, constant: i32, percent: i32) {
        let current_level: i32 = player.get_skills().get_level(stat_id);
        let damage: i32 = constant + ((((current_level * percent) as f64) / 100.0) as i32);
        if stat_id == Skill::HITS().get().id().unwrap() {
            player.damage(damage);
            return;
        }
        let new_level: i32 = current_level - damage;
        player.get_skills().set_level_4(stat_id, new_level, true, false);
    }
    pub fn healstat(player: &Player, stat_id: i32, constant: i32, percent: i32) {
        let current_level: i32 = player.get_skills().get_level(stat_id);
        let level_to_scale_potion_effect: i32 = player.get_skills().get_max_stat(stat_id);
        let new_level: i32 = current_level + constant + ((((level_to_scale_potion_effect * percent) as f64) / 100.0) as i32);
        player.get_skills().set_level_4(stat_id, i32::min(new_level, player.get_skills().get_max_stat(stat_id)), true, false);
    }
    pub fn addobject(id: i32, amount: i32, x: i32, y: i32, player: &Player) {
        player.get_world().register_item(&GroundItem::new_6(&player.get_world(), id, x, y, amount, player));
    }
    pub fn addobject_world_int_int_int_int(world: &World, id: i32, amount: i32, x: i32, y: i32) {
        world.register_item(&GroundItem::new_6(world, id, x, y, amount, &null::<Player>()));
    }
    pub fn addnpc_int_int_int_int_player(id: i32, x: i32, y: i32, time: i32, spawned_for: &Player) -> Npc {
        let npc: Npc = Npc::new_4(&spawned_for.get_world(), id, x, y);
        npc.set_should_respawn(false);
        npc.set_attribute(&s("spawnedFor"), &spawned_for.obj());
        spawned_for.get_world().register_npc(&npc);
        spawned_for.get_world().get_server().get_game_event_handler().add(&FunctionsSingleEvent1::new(&npc, &spawned_for.get_world(), &null(), time, &s("Spawn Pet NPC Timed")));
        return npc.clone();
    }
    pub fn addnpc(world: &World, id: i32, x: i32, y: i32) -> Npc {
        let npc: Npc = Npc::new_4(world, id, x, y);
        npc.set_should_respawn(false);
        world.register_npc(&npc);
        return npc.clone();
    }
    pub fn addnpc_6(player: &Player, id: i32, x: i32, y: i32, radius: i32, time: i32) -> Npc {
        let npc: Npc = Npc::new_5(&player.get_world(), id, x, y, radius);
        npc.set_should_respawn(false);
        player.get_world().register_npc(&npc);
        player.get_world().get_server().get_game_event_handler().add(&FunctionsSingleEvent2::new(&npc, &player.get_world(), &null(), time, &s("Spawn Radius NPC Timed")));
        return npc.clone();
    }
    pub fn addnpc_world_int_int_int_int(world: &World, id: i32, x: i32, y: i32, time: i32) -> Npc {
        let npc: Npc = Npc::new_4(world, id, x, y);
        npc.set_should_respawn(false);
        world.register_npc(&npc);
        world.get_server().get_game_event_handler().add(&FunctionsSingleEvent3::new(&npc, world, &null(), time, &s("Spawn NPC Timed")));
        return npc.clone();
    }
    pub fn addloc(o: &GameObject) {
        o.get_world().register_game_object(o);
    }
    pub fn addloc_3(world: &World, loc: &GameObjectLoc, time: i32) {
        world.get_server().get_game_event_handler().submit(&Runnable::new({ let world = world.clone(); let loc = loc.clone(); move || { world.delayed_spawn_object(&loc, time); } }), &s("Delayed Add Game Object"));
    }
    pub fn teleport(player: &Player, x: i32, y: i32) {
        player.teleport(x, y);
    }
    pub fn give(player: &Player, item: i32, amt: i32) {
        let items: Item = Item::new_int_int(item, amt);
        if !items.get_def(&player.get_world()).is_stackable() && amt > 1 {
            for i in 0..amt {
                player.get_carried_items().get_inventory().add(&Item::new_int_int(item, 1));
            }
        } else {
            player.get_carried_items().get_inventory().add(&items);
        }
    }
    pub fn ifheld(player: &Player, item: i32) -> bool {
        let retval: bool = player.get_carried_items().has_catalog_id(item);
        return retval;
    }
    pub fn ifheld_3(player: &Player, id: i32, amt: i32) -> bool {
        let mut amount: i32 = player.get_carried_items().get_inventory().count_id_2(id, &Optional::of(&Some(false)));
        let mut equipslot: i32 = -1;
        return amount >= amt;
    }
    pub fn changeloc(o: &GameObject, new_object: &GameObject) {
        o.get_world().replace_game_object(o, new_object);
    }
    pub fn changeloc_3(obj: &GameObject, delay: i32, replace_id: i32) {
        let replace_obj: GameObject = GameObject::new_world_point_int_int_int_int(&obj.get_world(), &obj.get_location(), replace_id, obj.get_id(), obj.get_direction(), obj.get_type());
        Functions::addloc(&replace_obj);
        Functions::addloc_3(&obj.get_world(), &obj.get_loc(), delay);
    }
    pub fn delloc(o: &GameObject) {
        o.get_world().unregister_game_object(o);
    }
    pub fn ifnearvisnpc(player: &Player, npc_id: i32, radius: i32) -> Npc {
        let script_context: ScriptContext = PluginTask::get_context_plugin_task().get_script_context();
        if script_context.is_null() {
            return null();
        }
        let npcs_in_view: List<Npc> = player.get_view_area().get_npcs_in_view();
        let mut closest_npc: Npc = null();
        for next in 0..radius {
            for n in npcs_in_view.each() {
                if n.get_id() == npc_id && n.within_range_point_int(&player.get_location(), next) && !n.is_busy() {
                    closest_npc = n.clone();
                }
            }
        }
        if !closest_npc.is_null() {
            script_context.set_interacting_npc(&closest_npc);
        }
        return closest_npc.clone();
    }
    pub fn ifnearvisnpc_player_int_ints(player: &Player, radius: i32, npc_id: &Array<i32>) -> Npc {
        let script_context: ScriptContext = PluginTask::get_context_plugin_task().get_script_context();
        if script_context.is_null() {
            return null();
        }
        let npcs_in_view: List<Npc> = player.get_view_area().get_npcs_in_view();
        let mut closest_npc: Npc = null();
        for next in 0..radius {
            for n in npcs_in_view.each() {
                for na in npc_id.each() {
                    if n.get_id() == na && n.within_range_point_int(&player.get_location(), next) && !n.is_busy() {
                        closest_npc = n.clone();
                    }
                }
            }
        }
        if !closest_npc.is_null() {
            script_context.set_interacting_npc(&closest_npc);
        }
        return closest_npc.clone();
    }
    pub fn npcsay<'a>(player: &'a Player, npc: &'a Npc, messages: &'a Array<Str>) -> Later<'a, ()> {
        Box::pin(async move {
            if !npc.is_null() && !player.in_combat() {
                let interaction: NpcInteraction = NpcInteraction::NPC_TALK_TO;
                NpcInteraction::set_interactions(npc, player, interaction);
            }
            for message in messages.each() {
                if !message.equals_ignore_case(&s("null")) {
                    if !npc.is_null() {
                        if npc.is_removed() {
                            return;
                        }
                        npc.get_update_flags().set_chat_message(&ChatMessage::new_mob_string_mob(npc, &message, player));
                    }
                }
                Functions::delay_1(Functions::normalize_ticks(Functions::calc_delay(&message), 640)).await;
            }
        })
    }
    pub fn delnpc(n: &Npc, should_respawn: bool) {
        n.set_should_respawn(should_respawn);
        n.remove();
    }
    pub fn changenpc(n: &Npc, new_id: i32, only_shift: bool) -> Npc {
        let new_npc: Npc = Npc::new_4(&n.get_world(), new_id, n.get_x(), n.get_y());
        new_npc.set_should_respawn(false);
        n.get_world().register_npc(&new_npc);
        if only_shift {
            n.set_should_respawn(false);
        }
        n.remove();
        return new_npc.clone();
    }
    pub fn ifbank(player: &Player, item: i32) -> bool {
        return player.get_bank().has_item_id(item);
    }
    pub fn ifbankorheld(player: &Player, id: i32) -> bool {
        return Functions::ifbank(player, id) || Functions::ifheld(player, id);
    }
    pub fn showbankpin<'a>(player: &'a Player, n: &'a Npc) -> Later<'a, Str> {
        Box::pin(async move {
            let mut entered_pin: Str = null();
            {
                if !n.is_null() {
                    Functions::npcsay(player, n, &arr!([s("whisper in my ear the bank pin, ok?")])).await;
                } else {
                    player.player_server_message(MessageType::QUEST, &s("Please enter your Bank PIN"));
                }
                entered_pin = s("");
                let mut pin_num: i32 = 0;
                let mut banker_is_annoyed: bool = false;
                for i in 0..4 {
                    let mut player_satisfied: bool = false;
                    while !player_satisfied {
                        if !n.is_null() {
                            if !banker_is_annoyed {
                                match entered_pin.length() {
                                    0 => {
                                        Functions::npcsay(player, n, &arr!([s("first number?")])).await;
                                    }
                                    1 => {
                                        Functions::npcsay(player, n, &arr!([s("ok, second number?")])).await;
                                    }
                                    2 => {
                                        Functions::npcsay(player, n, &arr!([s("third number?")])).await;
                                    }
                                    3 => {
                                        Functions::npcsay(player, n, &arr!([s("aaand final number?")])).await;
                                    }
                                    _ => {
                                        Functions::npcsay(player, n, &arr!([s("all mathematical reason has failed.")])).await;
                                        Functions::npcsay(player, n, &arr!([s("goodbye.")])).await;
                                        return null();
                                    }
                                }
                            } else {
                                match entered_pin.length() {
                                    0 => {
                                        Functions::npcsay(player, n, &arr!([s("what's the first number, then?")])).await;
                                    }
                                    1 => {
                                        Functions::npcsay(player, n, &arr!([s("what was the second number?")])).await;
                                    }
                                    2 => {
                                        Functions::npcsay(player, n, &arr!([s("third number?")])).await;
                                    }
                                    3 => {
                                        Functions::npcsay(player, n, &arr!([s("final number.")])).await;
                                    }
                                    _ => {
                                        Functions::npcsay(player, n, &arr!([s("all mathematical reason has failed.")])).await;
                                        Functions::npcsay(player, n, &arr!([s("goodbye.")])).await;
                                        return null();
                                    }
                                }
                                banker_is_annoyed = false;
                            }
                        }
                        pin_num = Functions::multi(player, &arr!([s("1 (one)"), s("2 (two)"), s("3 (three)"), s("4 (four)"), s("-- more --")])).await;
                        if pin_num == -1 {
                            return null();
                        }
                        if pin_num == 4 {
                            pin_num = Functions::multi(player, &arr!([s("5 (five)"), s("6 (six)"), s("7 (seven)"), s("8 (eight)"), s("-- more --")])).await;
                            if pin_num == -1 {
                                return null();
                            }
                            if pin_num == 4 {
                                pin_num = Functions::multi(player, &arr!([s("9 (nine)"), s("0 (zero)"), s("cycle back to 1"), s("please cancel"), s("i love you")])).await;
                                if pin_num == -1 {
                                    return null();
                                }
                                match pin_num {
                                    0 => {
                                        pin_num = 9;
                                        player_satisfied = true;
                                    }
                                    1 => {
                                        pin_num = 0;
                                        player_satisfied = true;
                                    }
                                    2 => {
                                        if !n.is_null() {
                                            Functions::npcsay(player, n, &arr!([s("ok no big deal, all good")])).await;
                                            banker_is_annoyed = true;
                                        }
                                        continue;
                                    }
                                    3 => {
                                        player.reset_menu_handler();
                                        return null();
                                    }
                                    4 => {
                                        if !n.is_null() {
                                            Functions::npcsay(player, n, &arr!([s("@red@*blushes*")])).await;
                                        } else {
                                            player.player_server_message(MessageType::QUEST, &s("You call out your love to the void, but no one answers."));
                                        }
                                        return null();
                                    }
                                    _ => {
                                    }
                                }
                            } else {
                                pin_num += 5;
                                player_satisfied = true;
                            }
                        } else {
                            pin_num += 1;
                            player_satisfied = true;
                        }
                    }
                    if pin_num < 0 || pin_num > 9 {
                        return null();
                    }
                    entered_pin = cat!(entered_pin, Str::format(&s("%d"), &arr!([pin_num.obj()])));
                }
            }
            return entered_pin.clone();
        })
    }
    pub fn removebankpin<'a>(player: &'a Player, n: &'a Npc) -> Later<'a, bool> {
        Box::pin(async move {
            let mut request: BankPinChangeRequest = null();
            let mut old_pin: Str = null();
            if !player.get_cache().has_key(&s("bank_pin")) {
                player.player_server_message(MessageType::QUEST, &s("You do not have a bank pin to remove"));
                return false;
            }
            old_pin = Functions::showbankpin(player, n).await;
            if old_pin.is_null() {
                player.player_server_message(MessageType::QUEST, &s("You have cancelled removing your bank pin"));
                return false;
            }
            request = BankPinChangeRequest::new(&player.get_world().get_server(), player, &old_pin, &null());
            player.get_world().get_server().get_login_executor().add(&request);
            while !request.is_processed() {
                Functions::delay().await;
            }
            return true;
        })
    }
    pub fn setbankpin<'a>(player: &'a Player, n: &'a Npc) -> Later<'a, bool> {
        Box::pin(async move {
            let mut request: BankPinChangeRequest = null();
            let mut new_pin: Str = null();
            if player.get_cache().has_key(&s("bank_pin")) {
                player.player_server_message(MessageType::QUEST, &s("You already have a bank pin"));
                return false;
            }
            new_pin = Functions::showbankpin(player, n).await;
            if new_pin.is_null() {
                player.player_server_message(MessageType::QUEST, &s("You have cancelled creating your bank pin"));
                return false;
            }
            request = BankPinChangeRequest::new(&player.get_world().get_server(), player, &null(), &new_pin);
            player.get_world().get_server().get_login_executor().add(&request);
            while !request.is_processed() {
                Functions::delay().await;
            }
            return true;
        })
    }
    pub fn changebankpin<'a>(player: &'a Player, n: &'a Npc) -> Later<'a, bool> {
        Box::pin(async move {
            let mut request: BankPinChangeRequest = null();
            let mut new_pin: Str = null();
            let mut old_pin: Str = null();
            if !player.get_cache().has_key(&s("bank_pin")) {
                player.player_server_message(MessageType::QUEST, &s("You do not have a bank pin to change"));
                return false;
            }
            old_pin = Functions::showbankpin(player, n).await;
            if old_pin.is_null() {
                player.player_server_message(MessageType::QUEST, &s("You have cancelled changing your bankpin"));
                return false;
            }
            Functions::npcsay(player, n, &arr!([s("ok now the new one.")])).await;
            new_pin = Functions::showbankpin(player, n).await;
            if new_pin.is_null() {
                player.player_server_message(MessageType::QUEST, &s("You have cancelled changing your bankpin"));
                return false;
            }
            request = BankPinChangeRequest::new(&player.get_world().get_server(), player, &old_pin, &new_pin);
            player.get_world().get_server().get_login_executor().add(&request);
            while !request.is_processed() {
                Functions::delay().await;
            }
            return true;
        })
    }
    pub fn validatebankpin<'a>(player: &'a Player, n: &'a Npc) -> Later<'a, bool> {
        Box::pin(async move {
            let mut request: BankPinVerifyRequest = null();
            let mut pin: Str = null();
            if !player.get_cache().has_key(&s("bank_pin")) {
                player.set_attribute(&s("bankpin"), &Object::from(true));
                return true;
            }
            if player.get_attribute_2(&s("bankpin"), &Some(false)).unwrap() {
                return true;
            }
            pin = Functions::showbankpin(player, n).await;
            if pin.is_null() {
                return false;
            }
            request = BankPinVerifyRequest::new(&player.get_world().get_server(), player, &pin);
            player.get_world().get_server().get_login_executor().add(&request);
            while !request.is_processed() {
                Functions::delay().await;
            }
            return player.get_attribute_2(&s("bankpin"), &Some(false)).unwrap();
        })
    }
    pub fn bankpinoptout<'a>(player: &'a Player, n: &'a Npc, concerned: bool) -> Later<'a, bool> {
        Box::pin(async move {
            Functions::say_3(player, n, &arr!([s("Can you please never mention bank pins to me again?")])).await;
            if !player.get_cache().has_key(&s("bank_pin")) {
                if !concerned {
                    Functions::npcsay(player, n, &arr!([s("Gladly.")])).await;
                    player.get_cache().store_string_long(&s("bankpin_optout"), 792);
                    if player.get_bank_pin_opt_out() {
                        Functions::npcsay(player, n, &arr!([s("I won't even mention that bank pins are a concept I know about."), s("If some of your items go missing,"), s("please note that we do not insure your items against loss."), s("If you change your mind about bank pins in the future, use a key on me.")])).await;
                        Functions::say_3(player, n, &arr!([s("Any key in particular?")])).await;
                        Functions::npcsay(player, n, &arr!([s("No, just any key will work."), s("And I'll set you back up with the latest in inauthentic bank security.")])).await;
                    } else {
                        Functions::npcsay(player, n, &arr!([s("yo it failed try again...")])).await;
                    }
                    return player.get_bank_pin_opt_out();
                }
                Functions::npcsay(player, n, &arr!([s("Err, are you sure?")])).await;
                Functions::npcsay(player, n, &arr!([s("You want me to stop even mentioning that enhanced security option?")])).await;
                let really_opt_out: i32 = Functions::multi_3(player, n, &arr!([s("Yes, it's inauthentic."), s("Yes, I don't think there's really any risk of being hacked."), s("Yes, I already have a really secure password."), s("No, actually, I shouldn't disable it...")])).await;
                match really_opt_out {
                    0 | 1 | 2 => {
                        Functions::npcsay(player, n, &arr!([s("Understandable.")])).await;
                        player.get_cache().store_string_long(&s("bankpin_optout"), really_opt_out as i64);
                        if player.get_bank_pin_opt_out() {
                            if really_opt_out == 1 {
                                Functions::npcsay(player, n, &arr!([s("but, it could happen you know")])).await;
                                Functions::npcsay(player, n, &arr!([s("Even in a tight-knit small community like this one."), s("Regardless,")])).await;
                            } else if really_opt_out == 2 {
                                Functions::npcsay(player, n, &arr!([s("I mean, maybe you do"), s("but even with a long password,"), s("you could still be keylogged or hacked some other way."), s("Regardless,")])).await;
                            }
                            Functions::npcsay(player, n, &arr!([s("I won't even mention that bank pins are a concept I know about then."), s("If some of your items go missing,"), s("please note that we do not insure your items against loss."), s("If you change your mind about bank pins in the future, use a key on me.")])).await;
                            Functions::say_3(player, n, &arr!([s("Any key in particular?")])).await;
                            Functions::npcsay(player, n, &arr!([s("No, just any key will work."), s("And I'll set you back up with the latest in inauthentic bank security.")])).await;
                            return player.get_bank_pin_opt_out();
                        } else {
                            Functions::npcsay(player, n, &arr!([s("Yep, really and totally completely understandable."), s("However, uhm, please try again ok?"), s("I've err,... dropped my hearing aide or something...")])).await;
                        }
                        return player.get_bank_pin_opt_out();
                    }
                    3 => {
                        Functions::npcsay(player, n, &arr!([s("I knew you had good common sense!")])).await;
                        Functions::npcsay(player, n, &arr!([s("We're very glad at the Bank of Runescape to offer this enhanced security feature to you.")])).await;
                        return player.get_bank_pin_opt_out();
                    }
                    _ => {
                        return player.get_bank_pin_opt_out();
                    }
                }
            } else {
                Functions::npcsay(player, n, &arr!([s("Err, maybe, but you'll need to remove your existing bank pin first.")])).await;
                return player.get_bank_pin_opt_out();
            }
            unreachable!()
        })
    }
    pub fn ifinterrupted() -> bool {
        let script_context: ScriptContext = PluginTask::get_context_plugin_task().get_script_context();
        if script_context.is_null() {
            return true;
        }
        let context_plugin: PluginTask = PluginTask::get_context_plugin_task();
        return false;
    }
    pub fn startbatch(total_batch: i32) {
        let script_context: ScriptContext = PluginTask::get_context_plugin_task().get_script_context();
        if script_context.is_null() {
            return;
        }
        let player: Player = script_context.get_context_player();
        if player.is_null() {
            return;
        }
        let batch: Batch = Batch::new(&player);
        batch.initialize(total_batch);
        batch.start();
        player.set_batch(&batch);
        script_context.set_batch(&batch);
    }
    pub fn sniff_batch_from_current_thread() -> Batch {
        let script_context: ScriptContext = PluginTask::get_context_plugin_task().get_script_context();
        let player: Player = script_context.get_context_player();
        if player.is_null() {
            return null();
        }
        return script_context.get_batch();
    }
    pub fn stopbatch() {
        Optional::of_nullable(&Functions::sniff_batch_from_current_thread()).if_present(|batch: &Batch| { batch.get_player().set_batch(&null()); });
        Optional::of_nullable(&Functions::sniff_batch_from_current_thread()).if_present(|x| x.stop());
    }
    pub fn updatebatchlocation(location: &Point) {
        Optional::of_nullable(&Functions::sniff_batch_from_current_thread()).if_present(|batch: &Batch| { batch.set_location(location); });
    }
    pub fn updatebatch() {
        Optional::of_nullable(&Functions::sniff_batch_from_current_thread()).if_present(|x| x.update());
    }
    pub fn isbatchcomplete() -> bool {
        let batch: Batch = Functions::sniff_batch_from_current_thread();
        return batch.is_null() || batch.is_complete();
    }
    pub fn calc_delay(message: &Str) -> i32 {
        return if message.length() >= 65 { 4 } else { 3 };
    }
    pub fn concat<T: Java>(array1: &T, array2: &T) -> T {
        concat_arrays(array1, array2)
    }
    pub fn in_array_objects_objects(os: &Array<Object>, o_array: &Array<Object>) -> bool {
        let mut found: bool = false;
        for o in os.each() {
            if Functions::in_array_object_objects(&o, o_array) {
                found = true;
                break;
            }
        }
        return found;
    }
    pub fn in_array_object_objects(o: &Object, o_array: &Array<Object>) -> bool {
        for object in o_array.each() {
            if o.same(&object) || o.equals(&object) {
                return true;
            }
        }
        return false;
    }
    pub fn in_array(o: i32, o_array: &Array<i32>) -> bool {
        for object in o_array.each() {
            if o == object {
                return true;
            }
        }
        return false;
    }
    pub fn starts_with_vowel(test_string: &Str) -> bool {
        let vowels: Str = s("aeiou");
        return vowels.index_of_char(Character::to_lower_case(test_string.char_at(0)) as i32) != -1;
    }
    pub fn can_receive(player: &Player, item: &Item) -> bool {
        return player.get_client_limitations().f().max_item_id.get() >= item.get_catalog_id();
    }
    pub fn compare_items_ids(item1: &Item, item2: &Item, id_a: i32, id_b: i32) -> bool {
        return item1.get_catalog_id() == id_a && item2.get_catalog_id() == id_b || item1.get_catalog_id() == id_b && item2.get_catalog_id() == id_a;
    }
    pub fn inc_stat(player: &Player, skill_id: Option<i32>, base_xp: Option<i32>, var_xp: Option<i32>) {
        Functions::inc_stat_5(player, skill_id, base_xp, var_xp, Some(false));
    }
    pub fn inc_stat_5(player: &Player, skill_id: Option<i32>, base_xp: Option<i32>, var_xp: Option<i32>, use_fatigue: Option<bool>) {
        if !skill_id.equals(&Skill::NONE().get().id()) && base_xp.unwrap() > 0 && var_xp.unwrap() >= 0 {
            player.inc_quest_exp(skill_id.unwrap(), player.get_skills().get_max_stat(skill_id.unwrap()) * var_xp.unwrap() + base_xp.unwrap(), use_fatigue.unwrap());
        }
    }
    pub fn inc_qp(player: &Player, quest_points: Option<i32>, show_message: bool) {
        if show_message {
            player.message(&cat!("@gre@You haved gained ", quest_points, " quest point", if quest_points.unwrap() > 1 { s("s") } else { s("") }, "!"));
        }
        if quest_points.unwrap() > 0 {
            player.inc_quest_points(quest_points.unwrap());
        }
    }
    pub fn at_quest_stages_player_questinterface_ints(player: &Player, quest: &QuestInterface, stage: &Array<i32>) -> bool {
        let mut flag: bool = false;
        for s_ in stage.each() {
            if Functions::at_quest_stage_player_questinterface_int(player, quest, s_) {
                flag = true;
            }
        }
        return flag;
    }
    pub fn at_quest_stages(player: &Player, q_id: i32, stage: &Array<i32>) -> bool {
        let mut flag: bool = false;
        for s_ in stage.each() {
            if Functions::at_quest_stage(player, q_id, s_) {
                flag = true;
            }
        }
        return flag;
    }
    pub fn at_quest_stage(player: &Player, q_id: i32, stage: i32) -> bool {
        return Functions::get_quest_stage(player, q_id) == stage;
    }
    pub fn at_quest_stage_player_questinterface_int(player: &Player, quest: &QuestInterface, stage: i32) -> bool {
        return Functions::get_quest_stage_player_questinterface(player, quest) == stage;
    }
    pub fn get_current_level(player: &Player, i: i32) -> i32 {
        return player.get_skills().get_level(i);
    }
    pub fn get_max_level(player: &Player, i: i32) -> i32 {
        return player.get_skills().get_max_stat(i);
    }
    pub fn set_current_level(player: &Player, skill: i32, level: i32) {
        player.get_skills().set_level_4(skill, level, true, false);
    }
    pub fn display_teleport_bubble(player: &Player, x: i32, y: i32, tele_grab: bool) {
        for o in player.get_view_area().get_players_in_view().each() {
            let o: Object = o.obj();
            let pt: Player = o.cast::<Player>();
            ActionSender::send_tele_bubble(&pt, x, y, tele_grab);
        }
    }
    pub fn npc_walk_from_player(player: &Player, n: &Npc) {
        if player.get_location().obj().equals(&n.get_location().obj()) {
            n.move_to_adjacent_tile();
        }
    }
    pub fn complete_quest<'a>(player: &'a Player, quest: &'a QuestInterface) -> Later<'a, ()> {
        Box::pin(async move {
            player.send_quest_complete(quest.get_quest_id()).await;
        })
    }
    pub fn random(low: i32, high: i32) -> i32 {
        return DataConversions::random(low, high);
    }
    pub fn create_ground_item_delayed_remove(i: &GroundItem, time: i32) {
        if i.get_loc().is_null() {
            i.get_world().get_server().get_game_event_handler().add(&FunctionsSingleEvent4::new(i, &i.get_world(), &null(), time, &s("Spawn Ground Item Timed")));
        }
    }
    pub fn is_object(obj: &GameObject, i: i32) -> bool {
        return obj.get_id() == i;
    }
    pub fn get_quest_stage_player_questinterface(player: &Player, quest: &QuestInterface) -> i32 {
        return player.get_quest_stage_questinterface(quest);
    }
    pub fn get_quest_stage(player: &Player, quest_id: i32) -> i32 {
        return player.get_quest_stage(quest_id);
    }
    pub fn set_quest_stage(player: &Player, quest: &QuestInterface, stage: i32) {
        player.update_quest_stage_questinterface_int(quest, stage);
    }
    pub fn open_chest_3(obj: &GameObject, delay: i32, chest_id: i32) {
        let chest: GameObject = GameObject::new_5(&obj.get_world(), &obj.get_location(), chest_id, obj.get_direction(), obj.get_type());
        Functions::changeloc(obj, &chest);
        Functions::addloc_3(&obj.get_world(), &obj.get_loc(), delay);
    }
    pub fn open_chest_2(obj: &GameObject, delay: i32) {
        Functions::open_chest_3(obj, delay, 339);
    }
    pub fn open_chest(obj: &GameObject) {
        Functions::open_chest_2(obj, 640 * 3);
    }
    pub fn close_cupboard(obj: &GameObject, player: &Player, cupboard_id: i32) {
        Functions::changeloc(obj, &GameObject::new_5(&obj.get_world(), &obj.get_location(), cupboard_id, obj.get_direction(), obj.get_type()));
        player.message(&s("You close the cupboard"));
    }
    pub fn open_cupboard(obj: &GameObject, player: &Player, cupboard_id: i32) {
        Functions::changeloc(obj, &GameObject::new_5(&obj.get_world(), &obj.get_location(), cupboard_id, obj.get_direction(), obj.get_type()));
        player.message(&s("You open the cupboard"));
    }
    pub fn close_generic_object(obj: &GameObject, player: &Player, object_id: i32, messages: &Array<Str>) {
        Functions::changeloc(obj, &GameObject::new_5(&obj.get_world(), &obj.get_location(), object_id, obj.get_direction(), obj.get_type()));
        for message in messages.each() {
            player.message(&message);
        }
    }
    pub fn open_generic_object(obj: &GameObject, player: &Player, object_id: i32, messages: &Array<Str>) {
        Functions::changeloc(obj, &GameObject::new_5(&obj.get_world(), &obj.get_location(), object_id, obj.get_direction(), obj.get_type()));
        for message in messages.each() {
            player.message(&message);
        }
    }
    pub fn do_tent_door(object: &GameObject, player: &Player) {
        if object.get_direction() == 0 {
            if object.get_location().obj().equals(&player.get_location().obj()) {
                Functions::teleport(player, object.get_x(), object.get_y() - 1);
            } else {
                Functions::teleport(player, object.get_x(), object.get_y());
            }
        }
        if object.get_direction() == 1 {
            if object.get_location().obj().equals(&player.get_location().obj()) {
                Functions::teleport(player, object.get_x() - 1, object.get_y());
            } else {
                Functions::teleport(player, object.get_x(), object.get_y());
            }
        }
        if object.get_direction() == 2 {
            if object.get_x() == player.get_x() && object.get_y() == player.get_y() + 1 {
                Functions::teleport(player, object.get_x(), object.get_y() + 1);
            } else if object.get_x() == player.get_x() - 1 && object.get_y() == player.get_y() {
                Functions::teleport(player, object.get_x() - 1, object.get_y());
            } else if object.get_x() == player.get_x() && object.get_y() == player.get_y() - 1 {
                Functions::teleport(player, object.get_x(), object.get_y() - 1);
            } else if object.get_x() == player.get_x() + 1 && object.get_y() == player.get_y() {
                Functions::teleport(player, object.get_x() + 1, object.get_y());
            } else if object.get_x() == player.get_x() + 1 && object.get_y() == player.get_y() + 1 {
                Functions::teleport(player, object.get_x() + 1, object.get_y() + 1);
            } else if object.get_x() == player.get_x() - 1 && object.get_y() == player.get_y() - 1 {
                Functions::teleport(player, object.get_x() - 1, object.get_y() - 1);
            }
        }
        if object.get_direction() == 3 {
            if object.get_x() == player.get_x() && object.get_y() == player.get_y() - 1 {
                Functions::teleport(player, object.get_x(), object.get_y() - 1);
            } else if object.get_x() == player.get_x() + 1 && object.get_y() == player.get_y() {
                Functions::teleport(player, object.get_x() + 1, object.get_y());
            } else if object.get_x() == player.get_x() && object.get_y() == player.get_y() + 1 {
                Functions::teleport(player, object.get_x(), object.get_y() + 1);
            } else if object.get_x() == player.get_x() - 1 && object.get_y() == player.get_y() {
                Functions::teleport(player, object.get_x() - 1, object.get_y());
            }
        }
    }
    pub fn do_wall_move_player(object: &GameObject, player: &Player, replace_id: i32, delay: i32, remove_object: bool) {
        if remove_object {
            let new_object: GameObject = GameObject::new_5(&object.get_world(), &object.get_location(), replace_id, object.get_direction(), object.get_type());
            if object.get_id() == replace_id {
                player.message(&s("Nothing interesting happens"));
                return;
            }
            if replace_id == -1 {
                Functions::delloc(object);
            } else {
                Functions::changeloc(object, &new_object);
            }
            Functions::addloc_3(&object.get_world(), &object.get_loc(), delay);
        }
        if object.get_direction() == 0 {
            if object.get_location().obj().equals(&player.get_location().obj()) {
                Functions::teleport(player, object.get_x(), object.get_y() - 1);
            } else {
                Functions::teleport(player, object.get_x(), object.get_y());
            }
        }
        if object.get_direction() == 1 {
            if object.get_location().obj().equals(&player.get_location().obj()) {
                Functions::teleport(player, object.get_x() - 1, object.get_y());
            } else {
                Functions::teleport(player, object.get_x(), object.get_y());
            }
        }
        if object.get_direction() == 2 {
            if object.get_x() == player.get_x() && object.get_y() == player.get_y() + 1 {
                Functions::teleport(player, object.get_x(), object.get_y() + 1);
            } else if object.get_x() == player.get_x() - 1 && object.get_y() == player.get_y() {
                Functions::teleport(player, object.get_x() - 1, object.get_y());
            } else if object.get_x() == player.get_x() && object.get_y() == player.get_y() - 1 {
                Functions::teleport(player, object.get_x(), object.get_y() - 1);
            } else if object.get_x() == player.get_x() + 1 && object.get_y() == player.get_y() {
                Functions::teleport(player, object.get_x() + 1, object.get_y());
            } else if object.get_x() == player.get_x() + 1 && object.get_y() == player.get_y() + 1 {
                Functions::teleport(player, object.get_x() + 1, object.get_y() + 1);
            } else if object.get_x() == player.get_x() - 1 && object.get_y() == player.get_y() - 1 {
                Functions::teleport(player, object.get_x() - 1, object.get_y() - 1);
            }
        }
        if object.get_direction() == 3 {
            if object.get_x() == player.get_x() && object.get_y() == player.get_y() - 1 {
                Functions::teleport(player, object.get_x(), object.get_y() - 1);
            } else if object.get_x() == player.get_x() + 1 && object.get_y() == player.get_y() {
                Functions::teleport(player, object.get_x() + 1, object.get_y());
            } else if object.get_x() == player.get_x() && object.get_y() == player.get_y() + 1 {
                Functions::teleport(player, object.get_x(), object.get_y() + 1);
            } else if object.get_x() == player.get_x() - 1 && object.get_y() == player.get_y() {
                Functions::teleport(player, object.get_x() - 1, object.get_y());
            } else if object.get_x() == player.get_x() - 1 && object.get_y() == player.get_y() + 1 {
                Functions::teleport(player, object.get_x() - 1, object.get_y() + 1);
            } else if object.get_x() == player.get_x() + 1 && object.get_y() == player.get_y() - 1 {
                Functions::teleport(player, object.get_x() + 1, object.get_y() - 1);
            }
        }
    }
    pub fn do_door(object: &GameObject, player: &Player) {
        Functions::do_door_3(object, player, 11);
    }
    pub fn do_door_3(object: &GameObject, player: &Player, replace_id: i32) {
        let new_object: GameObject = GameObject::new_5(&object.get_world(), &object.get_location(), replace_id, object.get_direction(), object.get_type());
        if object.get_id() == replace_id {
            player.message(&s("Nothing interesting happens"));
            return;
        }
        if replace_id == -1 {
            Functions::delloc(object);
        } else {
            player.play_sound(&s("opendoor"));
            Functions::changeloc(object, &new_object);
        }
        Functions::addloc_3(&object.get_world(), &object.get_loc(), 3000);
        if object.get_direction() == 0 {
            if object.get_location().obj().equals(&player.get_location().obj()) {
                Functions::teleport(player, object.get_x(), object.get_y() - 1);
            } else {
                Functions::teleport(player, object.get_x(), object.get_y());
            }
        }
        if object.get_direction() == 1 {
            if object.get_location().obj().equals(&player.get_location().obj()) {
                Functions::teleport(player, object.get_x() - 1, object.get_y());
            } else {
                Functions::teleport(player, object.get_x(), object.get_y());
            }
        }
        if object.get_direction() == 2 {
            if object.get_x() == player.get_x() && object.get_y() == player.get_y() + 1 {
                Functions::teleport(player, object.get_x(), object.get_y() + 1);
            } else if object.get_x() == player.get_x() - 1 && object.get_y() == player.get_y() {
                Functions::teleport(player, object.get_x() - 1, object.get_y());
            } else if object.get_x() == player.get_x() && object.get_y() == player.get_y() - 1 {
                Functions::teleport(player, object.get_x(), object.get_y() - 1);
            } else if object.get_x() == player.get_x() + 1 && object.get_y() == player.get_y() {
                Functions::teleport(player, object.get_x() + 1, object.get_y());
            }
        }
        if object.get_direction() == 3 {
            if object.get_x() == player.get_x() && object.get_y() == player.get_y() - 1 {
                Functions::teleport(player, object.get_x(), object.get_y() - 1);
            } else if object.get_x() == player.get_x() + 1 && object.get_y() == player.get_y() {
                Functions::teleport(player, object.get_x() + 1, object.get_y());
            } else if object.get_x() == player.get_x() && object.get_y() == player.get_y() + 1 {
                Functions::teleport(player, object.get_x(), object.get_y() + 1);
            } else if object.get_x() == player.get_x() - 1 && object.get_y() == player.get_y() {
                Functions::teleport(player, object.get_x() - 1, object.get_y());
            }
        }
    }
    pub fn do_gate<'a>(player: &'a Player, object: &'a GameObject) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::do_gate_3(player, object, 181).await;
        })
    }
    pub fn do_gate_3<'a>(player: &'a Player, object: &'a GameObject, replace_id: i32) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::do_gate_4(player, object, replace_id, &null()).await;
        })
    }
    pub fn do_gate_4<'a>(player: &'a Player, object: &'a GameObject, replace_id: i32, destination: &'a Point) -> Later<'a, ()> {
        Box::pin(async move {
            player.play_sound(&s("opendoor"));
            Functions::delloc(object);
            Functions::addloc(&GameObject::new_5(&object.get_world(), &object.get_location(), replace_id, object.get_direction(), object.get_type()));
            let dir: i32 = object.get_direction();
            let pdir: i32 = player.get_sprite();
            if !destination.is_null() && i32::abs(player.get_x() - destination.get_x()) <= 5 && i32::abs(player.get_y() - destination.get_y()) <= 5 {
                Functions::boundary_teleport(player, &Point::location(destination.get_x(), destination.get_y()));
            } else if dir == 0 {
                if player.get_x() >= object.get_x() {
                    Functions::boundary_teleport(player, &Point::location(object.get_x() - 1, object.get_y()));
                } else {
                    Functions::boundary_teleport(player, &Point::location(object.get_x(), object.get_y()));
                }
            } else if dir == 2 {
                if player.get_y() <= object.get_y() {
                    Functions::boundary_teleport(player, &Point::location(object.get_x(), object.get_y() + 1));
                } else {
                    Functions::boundary_teleport(player, &Point::location(object.get_x(), object.get_y()));
                }
            } else if dir == 4 {
                if player.get_x() > object.get_x() {
                    Functions::boundary_teleport(player, &Point::location(object.get_x(), object.get_y()));
                } else {
                    Functions::boundary_teleport(player, &Point::location(object.get_x() + 1, object.get_y()));
                }
            } else if dir == 6 {
                if player.get_y() >= object.get_y() {
                    Functions::boundary_teleport(player, &Point::location(object.get_x(), object.get_y() - 1));
                } else {
                    Functions::boundary_teleport(player, &Point::location(object.get_x(), object.get_y()));
                }
            } else {
                player.message(&s("Failure - Contact an administrator"));
            }
            player.set_sprite(pdir);
            Functions::delay_1(2).await;
            Functions::addloc(&GameObject::new(&object.get_world(), &object.get_loc()));
        })
    }
    pub fn npc_yell(player: &Player, npc: &Npc, messages: &Array<Str>) {
        for message in messages.each() {
            if !message.equals_ignore_case(&s("null")) {
                player.get_world().get_server().get_game_event_handler().submit(&Runnable::new({ let npc = npc.clone(); let message = message.clone(); let player = player.clone(); move || { npc.get_update_flags().set_chat_message(&ChatMessage::new_mob_string_mob(&npc, &message, &player)); } }), &s("NPC Yell"));
            }
        }
    }
    pub fn reset_gnome_cooking(player: &Player) {
        player.get_cache().remove(&s("gnome_recipe"));
    }
    pub fn reset_gnome_bartending(player: &Player) {
        player.get_cache().remove(&s("cocktail_recipe"));
    }
    pub fn boundary_teleport(player: &Player, location: &Point) {
        player.set_location(location);
    }
    pub fn config() -> ServerConfiguration {
        let script_context: ScriptContext = PluginTask::get_context_plugin_task().get_script_context();
        if script_context.is_null() {
            return null();
        }
        let player: Player = script_context.get_context_player();
        if player.is_null() {
            return null();
        }
        return player.get_config();
    }
}

class! {
    pub FunctionsSingleEvent1(FunctionsSingleEvent1Fields): SingleEvent, "com.openrsc.server.plugins.Functions$1" [] {
        c_npc: Npc,
    }
    methods {
        SINGLE_EVENT_ACTION: fn(&Obj) = |this| FunctionsSingleEvent1::of(this).action();
    }
}

impl FunctionsSingleEvent1 {
    pub fn new(c_npc: &Npc, world: &World, owner: &Player, delay: i32, descriptor: &Str) -> Self {
        let this = Self::create();
        this.f().c_npc.set(c_npc.clone());
        this.init(world, owner, delay, descriptor);
        this
    }
    pub fn init(&self, world: &World, owner: &Player, delay: i32, descriptor: &Str) {
        SingleEvent::init(self, world, owner, delay, descriptor);
    }
    pub fn action(&self) {
        self.f().c_npc.get().remove();
    }
}

class! {
    pub FunctionsSingleEvent2(FunctionsSingleEvent2Fields): SingleEvent, "com.openrsc.server.plugins.Functions$2" [] {
        c_npc: Npc,
    }
    methods {
        SINGLE_EVENT_ACTION: fn(&Obj) = |this| FunctionsSingleEvent2::of(this).action();
    }
}

impl FunctionsSingleEvent2 {
    pub fn new(c_npc: &Npc, world: &World, owner: &Player, delay: i32, descriptor: &Str) -> Self {
        let this = Self::create();
        this.f().c_npc.set(c_npc.clone());
        this.init(world, owner, delay, descriptor);
        this
    }
    pub fn init(&self, world: &World, owner: &Player, delay: i32, descriptor: &Str) {
        SingleEvent::init(self, world, owner, delay, descriptor);
    }
    pub fn action(&self) {
        self.f().c_npc.get().remove();
    }
}

class! {
    pub FunctionsSingleEvent3(FunctionsSingleEvent3Fields): SingleEvent, "com.openrsc.server.plugins.Functions$3" [] {
        c_npc: Npc,
    }
    methods {
        SINGLE_EVENT_ACTION: fn(&Obj) = |this| FunctionsSingleEvent3::of(this).action();
    }
}

impl FunctionsSingleEvent3 {
    pub fn new(c_npc: &Npc, world: &World, owner: &Player, delay: i32, descriptor: &Str) -> Self {
        let this = Self::create();
        this.f().c_npc.set(c_npc.clone());
        this.init(world, owner, delay, descriptor);
        this
    }
    pub fn init(&self, world: &World, owner: &Player, delay: i32, descriptor: &Str) {
        SingleEvent::init(self, world, owner, delay, descriptor);
    }
    pub fn action(&self) {
        self.f().c_npc.get().remove();
    }
}

class! {
    pub FunctionsSingleEvent4(FunctionsSingleEvent4Fields): SingleEvent, "com.openrsc.server.plugins.Functions$4" [] {
        c_i: GroundItem,
    }
    methods {
        SINGLE_EVENT_ACTION: fn(&Obj) = |this| FunctionsSingleEvent4::of(this).action();
    }
}

impl FunctionsSingleEvent4 {
    pub fn new(c_i: &GroundItem, world: &World, owner: &Player, delay: i32, descriptor: &Str) -> Self {
        let this = Self::create();
        this.f().c_i.set(c_i.clone());
        this.init(world, owner, delay, descriptor);
        this
    }
    pub fn init(&self, world: &World, owner: &Player, delay: i32, descriptor: &Str) {
        SingleEvent::init(self, world, owner, delay, descriptor);
    }
    pub fn action(&self) {
        self.f().c_i.get().get_world().unregister_item(&self.f().c_i.get());
    }
}
