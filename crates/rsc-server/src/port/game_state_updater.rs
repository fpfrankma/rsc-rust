// Translated from com.openrsc.server.GameStateUpdater by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub GameStateUpdater(GameStateUpdaterFields): Obj, "com.openrsc.server.GameStateUpdater" [] {
        server: Server,
    }
    methods {
    }
}

impl GameStateUpdater {
    pub fn new(server: &Server) -> Self {
        let this = Self::create();
        this.init(server);
        this
    }
    pub fn init(&self, server: &Server) {
        self.f().server.set(server.clone());
    }
    pub fn get_server(&self) -> Server {
        return self.f().server.get();
    }
    pub fn load(&self) {
    }
    pub fn unload(&self) {
    }
    pub fn send_update_packets(&self, player: &Player) {
        let result1: Result<Flow<()>, Throwable> = attempt(|| {
            self.update_players(player);
            self.update_player_appearances(player);
            self.update_npcs(player);
            self.update_npc_appearances(player);
            self.update_game_objects(player);
            self.update_wall_objects(player);
            self.update_ground_items(player);
            self.send_clear_locations(player);
            self.update_timeouts(player);
            Flow::Next
        });
        match result1 {
            Ok(Flow::Next) => {}
            Ok(_) => unreachable!(),
            Err(thrown) => {
                {
                    let e = thrown;
                    player.unregister(UnregisterForcefulness::FORCED, &cat!("Exception while updating player ", player.get_username()));
                }
            }
        }
    }
    pub fn update_timeouts(&self, player: &Player) {
        let cur_time: i64 = System::current_time_millis();
        let timeout_limit: i32 = 300000;
        let auto_save: i32 = 120000;
        let timed_events: i32 = 30000;
        if player.is_removed() || player.get_attribute_2(&s("dummyplayer"), &Some(false)).unwrap() {
            return;
        }
        if cur_time - player.get_last_save_time() >= (auto_save as i64) && player.logged_in() {
            player.time_increment_activity();
            player.save();
            player.set_last_save_time(cur_time);
        }
        if cur_time - player.get_last_client_activity() >= 30000 {
            player.unregister(UnregisterForcefulness::WAIT_UNTIL_COMBAT_ENDS, &s("Client activity time-out"));
        }
        if player.warned_to_move() {
            if cur_time - player.get_last_moved() >= ((timeout_limit + 60000) as i64) && player.logged_in() && !player.has_elevated_priveledges() && !(player.in_combat() && player.get_duel().is_duel_active()) {
                player.unregister(UnregisterForcefulness::FORCED, &s("Movement time-out"));
            } else if player.has_moved() {
                player.set_warned_to_move(false);
            }
        } else if timeout_limit > 0 && !player.is_mod() && cur_time - player.get_last_moved() >= (timeout_limit as i64) {
            player.message(&cat!("@cya@You have been standing here for ", timeout_limit / 60000, " mins! Please move to a new area"));
            player.set_warned_to_move(true);
        }
    }
    pub fn safe_npc_index(&self, player: &Player, npc_index: i32) -> i32 {
        return npc_index % player.get_client_limitations().f().max_server_id.get();
    }
    pub fn update_npcs(&self, player_to_update: &Player) {
        let struct_: MobsUpdateStruct = MobsUpdateStruct::new();
        let clear_struct: ClearMobsStruct = ClearMobsStruct::new();
        let is_retro_client: bool = false;
        if is_retro_client {
            let mobs_update: List<Object> = List::<Object>::new();
            let clear_idx: List<Option<i32>> = List::<Option<i32>>::new();
            {
                let it_: Iter<Npc> = player_to_update.get_local_npcs().iterator();
                while it_.has_next() {
                    let local_npc: Npc = it_.next();
                    if !local_npc.within_authentic_range_additionally(player_to_update) || !player_to_update.within_range(&local_npc) || local_npc.is_removed() || local_npc.is_respawning() || local_npc.is_teleporting() || local_npc.in_combat() {
                        if !local_npc.in_combat() || !local_npc.get_opponent().same(player_to_update) {
                            clear_idx.add(&Some(local_npc.get_index()));
                        }
                        it_.remove_last();
                    } else {
                        let offsets: Array<i8> = DataConversions::get_mob_position_offsets(&local_npc.get_location(), &player_to_update.get_location());
                        let x: i32 = offsets.at(0) as i32;
                        let y: i32 = offsets.at(1) as i32;
                        let packed: i32 = local_npc.get_index() << 6 | (x & 31) << 1 | (y & 31) >> 4;
                        mobs_update.add(&Object::from(packed as i16));
                        let packed2: i32 = (y & 15) << 4 | local_npc.get_sprite() & 15;
                        mobs_update.add(&Object::from(packed2 as i8));
                        mobs_update.add(&Object::from(local_npc.get_id() as i8));
                    }
                }
            }
            clear_struct.f().indices.set(clear_idx.clone());
            for new_npc in player_to_update.get_view_area().get_npcs_in_view().each() {
                if player_to_update.get_local_npcs().contains(&new_npc) || new_npc.is_removed() || new_npc.is_respawning() || new_npc.get_id() == NpcId::NED_BOAT.id() && !player_to_update.get_cache().has_key(&s("ned_hired")) || !new_npc.within_authentic_range_additionally(player_to_update) || !player_to_update.within_range(&new_npc) || new_npc.is_teleporting() && !new_npc.in_combat() {
                    continue;
                } else if player_to_update.get_local_npcs().size() >= 255 {
                    break;
                }
                let offsets: Array<i8> = DataConversions::get_mob_position_offsets(&new_npc.get_location(), &player_to_update.get_location());
                let x: i32 = offsets.at(0) as i32;
                let y: i32 = offsets.at(1) as i32;
                let packed: i32 = new_npc.get_index() << 6 | (x & 31) << 1 | (y & 31) >> 4;
                mobs_update.add(&Object::from(packed as i16));
                let packed2: i32 = (y & 15) << 4 | new_npc.get_sprite() & 15;
                mobs_update.add(&Object::from(packed2 as i8));
                mobs_update.add(&Object::from(new_npc.get_id() as i8));
                player_to_update.get_local_npcs().add(&new_npc);
            }
            struct_.f().mobs_update.set(mobs_update.clone());
        } else {
            let mobs_update: List<Entry<Option<i32>, Option<i32>>> = List::<Entry<Option<i32>, Option<i32>>>::new();
            let movement_update: i32 = 0;
            let update_not_required: i32 = 0;
            let update_required: i32 = 1;
            let not_moving: i32 = 1;
            let remove_npc: i32 = 3;
            mobs_update.add(&Entry::<Option<i32>, Option<i32>>::new_object_object(&Some(player_to_update.get_local_npcs().size()), &Some(8)));
            {
                let it_: Iter<Npc> = player_to_update.get_local_npcs().iterator();
                while it_.has_next() {
                    let local_npc: Npc = it_.next();
                    if local_npc.is_invisible_to(player_to_update) {
                        it_.remove_last();
                        mobs_update.add(&Entry::<Option<i32>, Option<i32>>::new_object_object(&Some(update_required), &Some(1)));
                        mobs_update.add(&Entry::<Option<i32>, Option<i32>>::new_object_object(&Some(not_moving), &Some(1)));
                        mobs_update.add(&Entry::<Option<i32>, Option<i32>>::new_object_object(&Some(remove_npc), &Some(2)));
                    }
                    if !local_npc.within_authentic_range_additionally(player_to_update) || !player_to_update.within_range(&local_npc) || local_npc.is_removed() || local_npc.is_teleporting() || local_npc.in_combat() || local_npc.is_respawning() {
                        it_.remove_last();
                        mobs_update.add(&Entry::<Option<i32>, Option<i32>>::new_object_object(&Some(update_required), &Some(1)));
                        mobs_update.add(&Entry::<Option<i32>, Option<i32>>::new_object_object(&Some(not_moving), &Some(1)));
                        mobs_update.add(&Entry::<Option<i32>, Option<i32>>::new_object_object(&Some(remove_npc), &Some(2)));
                    } else {
                        if local_npc.has_moved() {
                            mobs_update.add(&Entry::<Option<i32>, Option<i32>>::new_object_object(&Some(update_required), &Some(1)));
                            mobs_update.add(&Entry::<Option<i32>, Option<i32>>::new_object_object(&Some(movement_update), &Some(1)));
                            mobs_update.add(&Entry::<Option<i32>, Option<i32>>::new_object_object(&Some(local_npc.get_sprite()), &Some(3)));
                        } else if local_npc.sprite_changed() {
                            mobs_update.add(&Entry::<Option<i32>, Option<i32>>::new_object_object(&Some(update_required), &Some(1)));
                            mobs_update.add(&Entry::<Option<i32>, Option<i32>>::new_object_object(&Some(not_moving), &Some(1)));
                            mobs_update.add(&Entry::<Option<i32>, Option<i32>>::new_object_object(&Some(local_npc.get_sprite()), &Some(4)));
                        } else {
                            mobs_update.add(&Entry::<Option<i32>, Option<i32>>::new_object_object(&Some(update_not_required), &Some(1)));
                        }
                    }
                }
            }
            for new_npc in player_to_update.get_view_area().get_npcs_in_view().each() {
                if new_npc.is_invisible_to(player_to_update) {
                    continue;
                }
                if new_npc.get_id() == NpcId::NED_BOAT.id() && !player_to_update.get_cache().has_key(&s("ned_hired")) {
                    continue;
                }
                if player_to_update.get_local_npcs().contains(&new_npc) || new_npc.is_removed() || new_npc.is_respawning() || !new_npc.within_authentic_range_additionally(player_to_update) || !player_to_update.within_range(&new_npc) {
                    continue;
                } else if player_to_update.get_local_npcs().size() >= 255 {
                    break;
                }
                let offsets: Array<i8> = DataConversions::get_mob_position_offsets(&new_npc.get_location(), &player_to_update.get_location());
                let for_client115: bool = false;
                let for_client140: bool = false;
                mobs_update.add(&Entry::<Option<i32>, Option<i32>>::new_object_object(&Some(self.safe_npc_index(player_to_update, new_npc.get_index())), &Some(if for_client115 || for_client140 { 11 } else { 12 })));
                let for_authentic: bool = true;
                mobs_update.add(&Entry::<Option<i32>, Option<i32>>::new_object_object(&Some(offsets.at(0) as i32), &Some(if for_authentic { 5 } else { 6 })));
                mobs_update.add(&Entry::<Option<i32>, Option<i32>>::new_object_object(&Some(offsets.at(1) as i32), &Some(if for_authentic { 5 } else { 6 })));
                mobs_update.add(&Entry::<Option<i32>, Option<i32>>::new_object_object(&Some(new_npc.get_sprite()), &Some(4)));
                let num_bits: i32 = if for_client115 { 8 } else { if for_client140 { 9 } else { 10 } };
                mobs_update.add(&Entry::<Option<i32>, Option<i32>>::new_object_object(&Some(new_npc.get_id()), &Some(num_bits)));
                player_to_update.get_local_npcs().add(&new_npc);
            }
            struct_.f().mobs.set(mobs_update.clone());
        }
        if !clear_struct.f().indices.get().is_null() && clear_struct.f().indices.get().size() > 0 {
            ActionSender::try_finalize_and_send_packet(OpcodeOut::SEND_REMOVE_WORLD_NPC, &clear_struct, player_to_update);
        }
        ActionSender::try_finalize_and_send_packet(OpcodeOut::SEND_NPC_COORDS, &struct_, player_to_update);
    }
    pub fn update_players(&self, player_to_update: &Player) {
        let struct_: MobsUpdateStruct = MobsUpdateStruct::new();
        let clear_struct: ClearMobsStruct = ClearMobsStruct::new();
        let mid_region: Point = player_to_update.get_attribute::<Point>(&s("midpointRegion"));
        if !mid_region.is_null() {
            if !player_to_update.get_location().in_bounds(mid_region.get_x() - 32, mid_region.get_y() - 32, mid_region.get_x() + 32, mid_region.get_y() + 32) {
                player_to_update.set_next_region_load();
                player_to_update.change_zone();
            }
        } else {
            player_to_update.set_next_region_load();
        }
        let is_retro_client: bool = false;
        let uses_known_players: bool = true;
        if is_retro_client {
            let mobs_update: List<Object> = List::<Object>::new();
            let clear_idx: List<Option<i32>> = List::<Option<i32>>::new();
            mobs_update.add(&Object::from(player_to_update.get_index() as i16));
            mobs_update.add(&Object::from(player_to_update.get_x() as i16));
            mobs_update.add(&Object::from(player_to_update.get_y() as i16));
            mobs_update.add(&Object::from(player_to_update.get_sprite() as i8));
            if player_to_update.logged_in() {
                {
                    let it_: Iter<Player> = player_to_update.get_local_players().iterator();
                    while it_.has_next() {
                        let other_player: Player = it_.next();
                        if !other_player.within_authentic_range_additionally(player_to_update) || !player_to_update.within_range(&other_player) || !other_player.logged_in() || other_player.is_removed() || other_player.is_teleporting() || other_player.is_invisible_to(player_to_update) || other_player.in_combat() || other_player.has_moved() || other_player.is_unregistering() {
                            if (!other_player.has_moved() || !other_player.within_authentic_range_additionally(player_to_update) || !player_to_update.within_range(&other_player)) && !other_player.in_combat() {
                                clear_idx.add(&Some(other_player.get_index()));
                            }
                            it_.remove_last();
                            player_to_update.get_known_player_appearance_i_ds().remove(&Some(other_player.get_username_hash()));
                        } else {
                            let offsets: Array<i8> = DataConversions::get_mob_position_offsets(&other_player.get_location(), &player_to_update.get_location());
                            let x: i32 = offsets.at(0) as i32;
                            let y: i32 = offsets.at(1) as i32;
                            if other_player.obj().equals(&player_to_update.obj()) {
                                let packed: i32 = (x & 31) << 5 | y & 31;
                                mobs_update.add(&Object::from(packed as i16));
                                let packed2: i32 = other_player.get_index() << 4 | other_player.get_sprite() & 15;
                                mobs_update.add(&Object::from(packed2 as i16));
                            } else {
                                let packed: i32 = other_player.get_index() << 6 | (x & 31) << 1 | (y & 31) >> 4;
                                mobs_update.add(&Object::from(packed as i16));
                                let packed2: i32 = (y & 15) << 4 | other_player.get_sprite() & 15;
                                mobs_update.add(&Object::from(packed2 as i8));
                            }
                        }
                    }
                }
                clear_struct.f().indices.set(clear_idx.clone());
                for other_player in player_to_update.get_view_area().get_players_in_view().each() {
                    if player_to_update.get_local_players().contains(&other_player) || other_player.obj().equals(&player_to_update.obj()) || !other_player.within_authentic_range_additionally(player_to_update) || !other_player.within_range(player_to_update) || !other_player.logged_in() || other_player.is_unregistering() || other_player.is_removed() || other_player.is_invisible_to(player_to_update) || other_player.is_teleporting() && !other_player.in_combat() {
                        continue;
                    }
                    let offsets: Array<i8> = DataConversions::get_mob_position_offsets(&other_player.get_location(), &player_to_update.get_location());
                    let x: i32 = offsets.at(0) as i32;
                    let y: i32 = offsets.at(1) as i32;
                    if other_player.obj().equals(&player_to_update.obj()) {
                        let packed: i32 = (x & 31) << 5 | y & 31;
                        mobs_update.add(&Object::from(packed as i16));
                        let packed2: i32 = other_player.get_index() << 4 | other_player.get_sprite() & 15;
                        mobs_update.add(&Object::from(packed2 as i16));
                    } else {
                        let packed: i32 = other_player.get_index() << 6 | (x & 31) << 1 | (y & 31) >> 4;
                        mobs_update.add(&Object::from(packed as i16));
                        let packed2: i32 = (y & 15) << 4 | other_player.get_sprite() & 15;
                        mobs_update.add(&Object::from(packed2 as i8));
                    }
                    player_to_update.get_local_players().add(&other_player);
                    if player_to_update.get_local_players().size() >= 255 {
                        break;
                    }
                }
            }
            struct_.f().mobs_update.set(mobs_update.clone());
        } else {
            let mobs_update: List<Entry<Option<i32>, Option<i32>>> = List::<Entry<Option<i32>, Option<i32>>>::new();
            mobs_update.add(&Entry::<Option<i32>, Option<i32>>::new_object_object(&Some(player_to_update.get_x()), &Some(11)));
            mobs_update.add(&Entry::<Option<i32>, Option<i32>>::new_object_object(&Some(player_to_update.get_y()), &Some(13)));
            mobs_update.add(&Entry::<Option<i32>, Option<i32>>::new_object_object(&Some(player_to_update.get_sprite()), &Some(4)));
            mobs_update.add(&Entry::<Option<i32>, Option<i32>>::new_object_object(&Some(player_to_update.get_local_players().size()), &Some(8)));
            if player_to_update.logged_in() {
                {
                    let it_: Iter<Player> = player_to_update.get_local_players().iterator();
                    while it_.has_next() {
                        let other_player: Player = it_.next();
                        if !other_player.within_authentic_range_additionally(player_to_update) || !player_to_update.within_range(&other_player) || !other_player.logged_in() || other_player.is_removed() || other_player.is_teleporting() || other_player.is_invisible_to(player_to_update) || other_player.in_combat() || other_player.has_moved() {
                            mobs_update.add(&Entry::<Option<i32>, Option<i32>>::new_object_object(&Some(1), &Some(1)));
                            mobs_update.add(&Entry::<Option<i32>, Option<i32>>::new_object_object(&Some(1), &Some(1)));
                            mobs_update.add(&Entry::<Option<i32>, Option<i32>>::new_object_object(&Some(3), &Some(2)));
                            it_.remove_last();
                            player_to_update.get_known_player_appearance_i_ds().remove(&Some(other_player.get_username_hash()));
                        } else {
                            if !other_player.has_moved() && !other_player.sprite_changed() {
                                mobs_update.add(&Entry::<Option<i32>, Option<i32>>::new_object_object(&Some(0), &Some(1)));
                            } else {
                                if other_player.has_moved() {
                                    mobs_update.add(&Entry::<Option<i32>, Option<i32>>::new_object_object(&Some(1), &Some(1)));
                                    mobs_update.add(&Entry::<Option<i32>, Option<i32>>::new_object_object(&Some(0), &Some(1)));
                                    mobs_update.add(&Entry::<Option<i32>, Option<i32>>::new_object_object(&Some(other_player.get_sprite()), &Some(3)));
                                } else if other_player.sprite_changed() {
                                    mobs_update.add(&Entry::<Option<i32>, Option<i32>>::new_object_object(&Some(1), &Some(1)));
                                    mobs_update.add(&Entry::<Option<i32>, Option<i32>>::new_object_object(&Some(1), &Some(1)));
                                    mobs_update.add(&Entry::<Option<i32>, Option<i32>>::new_object_object(&Some(other_player.get_sprite()), &Some(4)));
                                }
                            }
                        }
                    }
                }
                for other_player in player_to_update.get_view_area().get_players_in_view().each() {
                    if player_to_update.get_local_players().contains(&other_player) || other_player.obj().equals(&player_to_update.obj()) || !other_player.within_authentic_range_additionally(player_to_update) || !other_player.within_range(player_to_update) || !other_player.logged_in() || other_player.is_removed() || other_player.is_invisible_to(player_to_update) || other_player.is_teleporting() && !other_player.in_combat() {
                        continue;
                    }
                    let offsets: Array<i8> = DataConversions::get_mob_position_offsets(&other_player.get_location(), &player_to_update.get_location());
                    mobs_update.add(&Entry::<Option<i32>, Option<i32>>::new_object_object(&Some(other_player.get_index()), &Some(11)));
                    let for_authentic: bool = true;
                    mobs_update.add(&Entry::<Option<i32>, Option<i32>>::new_object_object(&Some(offsets.at(0) as i32), &Some(if for_authentic { 5 } else { 6 })));
                    mobs_update.add(&Entry::<Option<i32>, Option<i32>>::new_object_object(&Some(offsets.at(1) as i32), &Some(if for_authentic { 5 } else { 6 })));
                    mobs_update.add(&Entry::<Option<i32>, Option<i32>>::new_object_object(&Some(other_player.get_sprite()), &Some(4)));
                    if uses_known_players {
                        mobs_update.add(&Entry::<Option<i32>, Option<i32>>::new_object_object(&Some(if player_to_update.is_known_player(other_player.get_index()) { 1 } else { 0 }), &Some(1)));
                    }
                    player_to_update.get_local_players().add(&other_player);
                    if player_to_update.get_local_players().size() >= 255 {
                        break;
                    }
                }
            }
            struct_.f().mobs.set(mobs_update.clone());
        }
        if !clear_struct.f().indices.get().is_null() && clear_struct.f().indices.get().size() > 0 {
            ActionSender::try_finalize_and_send_packet(OpcodeOut::SEND_REMOVE_WORLD_PLAYER, &clear_struct, player_to_update);
        }
        ActionSender::try_finalize_and_send_packet(OpcodeOut::SEND_PLAYER_COORDS, &struct_, player_to_update);
    }
    pub fn update_npc_appearances(&self, player: &Player) {
        let npcs_needing_hits_update: List<Damage> = List::<Damage>::new();
        let npc_messages_needing_displayed: List<ChatMessage> = List::<ChatMessage>::new();
        let npc_projectiles_needing_displayed: List<Projectile> = List::<Projectile>::new();
        let npc_skulls_needing_displayed: List<Skull> = List::<Skull>::new();
        let npc_wields_needing_displayed: List<Wield> = List::<Wield>::new();
        let npc_bubbles_needing_displayed: List<BubbleNpc> = List::<BubbleNpc>::new();
        for npc in player.get_local_npcs().each() {
            let update_flags: UpdateFlags = npc.get_update_flags();
            if update_flags.has_chat_message() {
                let chat_message: ChatMessage = update_flags.get_chat_message();
                npc_messages_needing_displayed.add(&chat_message);
            }
            if update_flags.has_skulled() {
                let skull: Skull = update_flags.get_skull().get();
                npc_skulls_needing_displayed.add(&skull);
            }
            if update_flags.changed_wield() {
                let wield: Wield = update_flags.get_wield().get();
                npc_wields_needing_displayed.add(&wield);
            }
            if update_flags.changed_wield2() {
                let wield2: Wield = update_flags.get_wield2().get();
                npc_wields_needing_displayed.add(&wield2);
            }
            if update_flags.has_taken_damage() {
                let damage: Damage = update_flags.get_damage().get();
                npcs_needing_hits_update.add(&damage);
            }
            if update_flags.has_fired_projectile() {
                let projectile_fired: Projectile = update_flags.get_projectile().get();
                if projectile_fired.get_caster().get_index() != -1 && projectile_fired.get_victim().get_index() != -1 {
                    npc_projectiles_needing_displayed.add(&projectile_fired);
                }
            }
            if update_flags.has_bubble_npc() {
                let bubble: BubbleNpc = update_flags.get_action_bubble_npc().get();
                npc_bubbles_needing_displayed.add(&bubble);
            }
        }
        let mut update_size: i32 = npc_messages_needing_displayed.size() + npcs_needing_hits_update.size();
        if update_size > 0 {
            let struct_: AppearanceUpdateStruct = AppearanceUpdateStruct::new();
            let updates: List<Object> = List::<Object>::new();
            updates.add(&Object::from(update_size as i16));
            let mut chat_message: ChatMessage = null();
            while !({ let given: ChatMessage = npc_messages_needing_displayed.poll(); chat_message = given.clone(); given }).is_null() {
                updates.add(&Object::from(self.safe_npc_index(player, chat_message.get_sender().get_index()) as i16));
                updates.add(&1_i8.obj());
                updates.add(&Object::from((if chat_message.get_recipient().is_null() { -1 } else { chat_message.get_recipient().get_index() }) as i16));
                if ActionSender::is_retro_client(player) {
                    updates.add(&Object::from(chat_message.get_message_string().length() as i8));
                    updates.add(&chat_message.get_message_string().obj());
                } else {
                    updates.add(&RSCString::new(&chat_message.get_message_string()).obj());
                }
            }
            let mut npc_needing_hits_update: Damage = null();
            while !({ let given: Damage = npcs_needing_hits_update.poll(); npc_needing_hits_update = given.clone(); given }).is_null() {
                updates.add(&Object::from(self.safe_npc_index(player, npc_needing_hits_update.get_index()) as i16));
                updates.add(&2_i8.obj());
                updates.add(&Object::from(npc_needing_hits_update.get_damage() as i8));
                updates.add(&Object::from(npc_needing_hits_update.get_cur_hits() as i8));
                updates.add(&Object::from(npc_needing_hits_update.get_max_hits() as i8));
            }
            struct_.f().info.set(updates.clone());
            ActionSender::try_finalize_and_send_packet(OpcodeOut::SEND_UPDATE_NPC, &struct_, player);
        }
    }
    pub fn update_player_appearances(&self, player: &Player) {
        let bubbles_needing_displayed: List<Bubble> = List::<Bubble>::new();
        let chat_messages_needing_displayed: List<ChatMessage> = List::<ChatMessage>::new();
        let projectiles_needing_displayed: List<Projectile> = List::<Projectile>::new();
        let players_needing_damage_update: List<Damage> = List::<Damage>::new();
        let players_needing_hp_update: List<HpUpdate> = List::<HpUpdate>::new();
        let players_needing_appearance_update: List<Player> = List::<Player>::new();
        if player.get_update_flags().has_bubble() {
            let bubble: Bubble = player.get_update_flags().get_action_bubble().get();
            bubbles_needing_displayed.add(&bubble);
        }
        if player.get_update_flags().has_fired_projectile() {
            let projectile_fired: Projectile = player.get_update_flags().get_projectile().get();
            if projectile_fired.get_caster().get_index() != -1 && projectile_fired.get_victim().get_index() != -1 {
                projectiles_needing_displayed.add(&projectile_fired);
            }
        }
        if player.get_update_flags().has_chat_message() {
            let chat_message: ChatMessage = player.get_update_flags().get_chat_message();
            if !chat_message.get_muted() || player.has_elevated_priveledges() {
                if !((chat_message.get_recipient().is_null() || chat_message.get_recipient().is_player()) && chat_message.get_sender().cast::<Player>().get_username_hash() == player.get_username_hash()) || player.get_update_flags().is_plugin_chat_message().get() {
                    chat_messages_needing_displayed.add(&chat_message);
                }
            }
        }
        if player.get_update_flags().has_taken_damage() {
            let damage: Damage = player.get_update_flags().get_damage().get();
            players_needing_damage_update.add(&damage);
        }
        if player.get_update_flags().has_taken_hp_update() {
            let hp_update: HpUpdate = player.get_update_flags().get_hp_update().get();
            players_needing_hp_update.add(&hp_update);
        }
        if player.get_update_flags().has_appearance_changed() {
            players_needing_appearance_update.add(player);
        }
        for other_player in player.get_local_players().each() {
            let update_flags: UpdateFlags = other_player.get_update_flags();
            let block_all: bool = (player.get_settings().get_privacy_setting(PlayerSettings::PRIVACY_BLOCK_CHAT_MESSAGES, false) as i32) == PlayerSettingsBlockingMode::All.id();
            let block_none: bool = (player.get_settings().get_privacy_setting(PlayerSettings::PRIVACY_BLOCK_CHAT_MESSAGES, false) as i32) == PlayerSettingsBlockingMode::None.id();
            if update_flags.has_bubble() {
                let bubble: Bubble = update_flags.get_action_bubble().get();
                bubbles_needing_displayed.add(&bubble);
            }
            if update_flags.has_fired_projectile() {
                let projectile_fired: Projectile = update_flags.get_projectile().get();
                projectiles_needing_displayed.add(&projectile_fired);
            }
            if update_flags.has_chat_message() && ((player.get_social().is_friends_with(other_player.get_username_hash()) && !block_all || !player.get_social().is_friends_with(other_player.get_username_hash()) && block_none) && !player.get_social().is_ignoring(other_player.get_username_hash()) || player.is_mod() || other_player.is_mod() || !update_flags.get_chat_message().get_recipient().is_null()) {
                let chat_message: ChatMessage = update_flags.get_chat_message();
                if !chat_message.get_muted() || player.has_elevated_priveledges() {
                    chat_messages_needing_displayed.add(&chat_message);
                }
            }
            if update_flags.has_taken_damage() {
                let damage: Damage = update_flags.get_damage().get();
                players_needing_damage_update.add(&damage);
            }
            if update_flags.has_taken_hp_update() {
                let hp_update: HpUpdate = update_flags.get_hp_update().get();
                players_needing_hp_update.add(&hp_update);
            }
            if player.requires_appearance_update_for(&other_player) {
                players_needing_appearance_update.add(&other_player);
            }
        }
        self.issue_player_appearance_update_packet(player, &bubbles_needing_displayed, &chat_messages_needing_displayed, &projectiles_needing_displayed, &players_needing_damage_update, &players_needing_hp_update, &players_needing_appearance_update);
    }
    pub fn issue_player_appearance_update_packet(&self, player: &Player, bubbles_needing_displayed: &List<Bubble>, chat_messages_needing_displayed: &List<ChatMessage>, projectiles_needing_displayed: &List<Projectile>, players_needing_damage_update: &List<Damage>, players_needing_hp_update: &List<HpUpdate>, players_needing_appearance_update: &List<Player>) {
        if player.logged_in() {
            let players_needing_appearance_update_size: i32 = players_needing_appearance_update.size();
            let update_size: i32 = bubbles_needing_displayed.size() + chat_messages_needing_displayed.size() + players_needing_damage_update.size() + projectiles_needing_displayed.size() + players_needing_appearance_update_size;
            if update_size > 0 {
                let main_struct: AppearanceUpdateStruct = AppearanceUpdateStruct::new();
                let alt_struct: AppearanceUpdateStruct = AppearanceUpdateStruct::new();
                let is_retro_client: bool = false;
                let is_custom_client: bool = false;
                let appearance_update_with_username_hash: bool = true;
                let updates_main: List<Object> = List::<Object>::new();
                let updates_alt: List<Object> = List::<Object>::new();
                if is_retro_client {
                    if update_size - players_needing_appearance_update_size > 0 {
                        updates_main.add(&Object::from((update_size - players_needing_appearance_update_size) as i16));
                    }
                    if players_needing_appearance_update_size > 0 {
                        updates_alt.add(&Object::from(players_needing_appearance_update_size as i16));
                    }
                } else {
                    updates_main.add(&Object::from(update_size as i16));
                }
                let mut b: Bubble = null();
                while !({ let given: Bubble = bubbles_needing_displayed.poll(); b = given.clone(); given }).is_null() {
                    updates_main.add(&Object::from(b.get_owner().get_index() as i16));
                    updates_main.add(&0_i8.obj());
                    updates_main.add(&Object::from(b.get_id() as i16));
                }
                let mut cm: ChatMessage = null();
                while !({ let given: ChatMessage = chat_messages_needing_displayed.poll(); cm = given.clone(); given }).is_null() {
                    let sender: Player = cm.get_sender().cast::<Player>();
                    let tutorial_player: bool = sender.get_location().on_tutorial_island() && !sender.has_elevated_priveledges();
                    let muted: bool = cm.get_muted();
                    let mut update_type: i32 = 0;
                    if cm.get_recipient().is_null() {
                        if tutorial_player || muted {
                            update_type = 7;
                        } else {
                            update_type = 1;
                        }
                    } else {
                        if cm.get_recipient().is::<Player>() {
                            if tutorial_player || muted {
                                update_type = 7;
                            } else {
                                update_type = 6;
                            }
                        } else {
                            update_type = 6;
                        }
                    }
                    if is_custom_client {
                        updates_main.add(&Object::from(cm.get_sender().get_index() as i16));
                        updates_main.add(&Object::from(update_type as i8));
                        if update_type == 1 || update_type == 7 {
                            if !cm.get_sender().is_null() && cm.get_sender().is::<Player>() {
                                updates_main.add(&sender.get_icon().obj());
                            }
                        }
                        if update_type == 7 {
                            updates_main.add(&Object::from((if sender.is_muted() { 1 } else { 0 }) as i8));
                            updates_main.add(&Object::from((if sender.get_location().on_tutorial_island() { 1 } else { 0 }) as i8));
                        }
                        if update_type != 7 || player.is_admin() {
                            updates_main.add(&cm.get_message_string().obj());
                        } else {
                            updates_main.add(&s("").obj());
                        }
                    } else {
                        let mut message: Str = cm.get_message_string();
                        if update_type == 7 {
                            if player.has_elevated_priveledges() {
                                message = cat!("(Muted) ", message);
                                if cm.get_recipient().is_null() {
                                    update_type = 1;
                                } else {
                                    update_type = 6;
                                }
                            }
                        }
                        if update_type != 7 {
                            updates_main.add(&Object::from(cm.get_sender().get_index() as i16));
                            updates_main.add(&Object::from((if !is_retro_client { update_type } else { 1 }) as i8));
                            if update_type != 6 && is_custom_client {
                                updates_main.add(&sender.get_icon_authentic().obj());
                            }
                            if is_retro_client {
                                let mut message_use: Str = message.clone();
                                if update_type == 6 {
                                    message_use = cat!("@que@", message);
                                }
                                updates_main.add(&Object::from(message_use.length() as i8));
                                updates_main.add(&message_use.obj());
                            } else {
                                updates_main.add(&RSCString::new(&message).obj());
                            }
                        } else {
                        }
                    }
                }
                let mut player_needing_hits_update: Damage = null();
                while !({ let given: Damage = players_needing_damage_update.poll(); player_needing_hits_update = given.clone(); given }).is_null() {
                    updates_main.add(&Object::from(player_needing_hits_update.get_index() as i16));
                    updates_main.add(&2_i8.obj());
                    updates_main.add(&Object::from(player_needing_hits_update.get_damage() as i8));
                    updates_main.add(&Object::from(player_needing_hits_update.get_cur_hits() as i8));
                    updates_main.add(&Object::from(player_needing_hits_update.get_max_hits() as i8));
                }
                let mut projectile: Projectile = null();
                while !({ let given: Projectile = projectiles_needing_displayed.poll(); projectile = given.clone(); given }).is_null() {
                    let victim: Entity = projectile.get_victim().up();
                    if victim.is_npc() {
                        updates_main.add(&Object::from(projectile.get_caster().get_index() as i16));
                        updates_main.add(&3_i8.obj());
                        updates_main.add(&Object::from(projectile.get_type() as i16));
                        updates_main.add(&Object::from(victim.get_index() as i16));
                    } else if victim.is_player() {
                        updates_main.add(&Object::from(projectile.get_caster().get_index() as i16));
                        updates_main.add(&4_i8.obj());
                        updates_main.add(&Object::from(projectile.get_type() as i16));
                        updates_main.add(&Object::from(victim.get_index() as i16));
                    }
                }
                let mut player_needing_appearance_update: Player = null();
                while !({ let given: Player = players_needing_appearance_update.poll(); player_needing_appearance_update = given.clone(); given }).is_null() {
                    let appearance: PlayerAppearance = player_needing_appearance_update.get_settings().get_appearance();
                    if is_retro_client {
                        updates_alt.add(&Object::from(player_needing_appearance_update.get_index() as i16));
                        updates_alt.add(&Object::from(player_needing_appearance_update.get_index() as i16));
                        updates_alt.add(&DataConversions::username_to_hash(&player_needing_appearance_update.get_username()).obj());
                    } else {
                        updates_main.add(&Object::from(player_needing_appearance_update.get_index() as i16));
                        updates_main.add(&5_i8.obj());
                        if appearance_update_with_username_hash {
                            updates_main.add(&Object::from(player.get_appearance_id() as i16));
                            updates_main.add(&DataConversions::username_to_hash(&player_needing_appearance_update.get_username()).obj());
                        } else {
                        }
                    }
                    if !player_needing_appearance_update.get_possessing().is_null() {
                        if is_retro_client {
                            updates_alt.add(&0_i8.obj());
                        } else {
                            updates_main.add(&0_i8.obj());
                        }
                    } else if !is_custom_client && (player_needing_appearance_update.state_is_invisible() || player_needing_appearance_update.state_is_invulnerable()) {
                        let worn_items: Array<i32> = player_needing_appearance_update.get_worn_items();
                        let mut boot_colour: i32 = worn_items.at(AppearanceId::SLOT_BOOTS);
                        if worn_items.at(AppearanceId::SLOT_BOOTS) == 0 {
                            if is_retro_client {
                                boot_colour = AppearanceId::LEATHER_BOOTS.id();
                            } else {
                                boot_colour = AppearanceId::SHADOW_WARRIOR_BOOTS.id();
                            }
                        }
                        let mut shield_sprite: i32 = 0;
                        if player_needing_appearance_update.state_is_invulnerable() {
                            if is_retro_client {
                                if worn_items.at(AppearanceId::SLOT_SHIELD) == AppearanceId::ADAMANTITE_SQUARE_SHIELD.id() {
                                    shield_sprite = AppearanceId::WOODEN_SHIELD.id();
                                } else {
                                    shield_sprite = AppearanceId::ADAMANTITE_SQUARE_SHIELD.id();
                                }
                            } else {
                                if worn_items.at(AppearanceId::SLOT_SHIELD) == AppearanceId::DRAGON_SQUARE_SHIELD.id() {
                                    shield_sprite = AppearanceId::RUNE_SQUARE_SHIELD.id();
                                } else {
                                    shield_sprite = AppearanceId::DRAGON_SQUARE_SHIELD.id();
                                }
                            }
                        }
                        let mut glove_colour: i32 = worn_items.at(AppearanceId::SLOT_GLOVES);
                        if worn_items.at(AppearanceId::SLOT_GLOVES) == 0 && worn_items.at(AppearanceId::SLOT_WEAPON) != 0 {
                            glove_colour = AppearanceId::LEATHER_GLOVES.id();
                        }
                        let mut head_sprite: i32 = 0;
                        let mut hat_sprite: i32 = 0;
                        let mut body_sprite: i32 = 0;
                        let mut leg_sprite: i32 = 0;
                        let mut pants_sprite: i32 = 0;
                        let mut shirt_sprite: i32 = 0;
                        let mut amulet_sprite: i32 = worn_items.at(AppearanceId::SLOT_AMULET);
                        if !player_needing_appearance_update.state_is_invisible() {
                            head_sprite = worn_items.at(AppearanceId::SLOT_HEAD);
                            if worn_items.at(AppearanceId::SLOT_HAT) == 0 {
                                hat_sprite = AppearanceId::LARGE_BLACK_HELMET.id();
                                head_sprite = AppearanceId::NOTHING.id();
                            } else {
                                hat_sprite = worn_items.at(AppearanceId::SLOT_HAT);
                            }
                            if is_retro_client {
                                body_sprite = AppearanceId::DARKWIZARDS_ROBE.id();
                                leg_sprite = AppearanceId::BLACK_SKIRT.id();
                            } else {
                                body_sprite = AppearanceId::SHADOW_WARRIOR_ROBE.id();
                                leg_sprite = AppearanceId::SHADOW_WARRIOR_SKIRT.id();
                            }
                            pants_sprite = AppearanceId::COLOURED_PANTS.id();
                            shirt_sprite = AppearanceId::FEMALE_BODY.id();
                            if is_retro_client {
                                glove_colour = AppearanceId::LEATHER_GLOVES.id();
                                amulet_sprite = AppearanceId::SILVER_NECKLACE.id();
                            } else {
                                glove_colour = AppearanceId::ICE_GLOVES.id();
                                amulet_sprite = AppearanceId::PENDANT_OF_LUCIEN.id();
                            }
                        }
                        if is_retro_client {
                            updates_alt.add(&11_i8.obj());
                            updates_alt.add(&Object::from((AppearanceRetroConverter::convert(head_sprite).unwrap() & 255) as u16));
                            updates_alt.add(&Object::from((AppearanceRetroConverter::convert(shirt_sprite).unwrap() & 255) as u16));
                            updates_alt.add(&Object::from((AppearanceRetroConverter::convert(pants_sprite).unwrap() & 255) as u16));
                            updates_alt.add(&Object::from((AppearanceRetroConverter::convert(shield_sprite).unwrap() & 255) as u16));
                            updates_alt.add(&Object::from((AppearanceRetroConverter::convert(worn_items.at(AppearanceId::SLOT_WEAPON)).unwrap() & 255) as u16));
                            updates_alt.add(&Object::from((AppearanceRetroConverter::convert(hat_sprite).unwrap() & 255) as u16));
                            updates_alt.add(&Object::from((AppearanceRetroConverter::convert(body_sprite).unwrap() & 255) as u16));
                            updates_alt.add(&Object::from((AppearanceRetroConverter::convert(leg_sprite).unwrap() & 255) as u16));
                            updates_alt.add(&Object::from((AppearanceRetroConverter::convert(glove_colour).unwrap() & 255) as u16));
                            updates_alt.add(&Object::from((AppearanceRetroConverter::convert(boot_colour).unwrap() & 255) as u16));
                            updates_alt.add(&Object::from((AppearanceRetroConverter::convert(amulet_sprite).unwrap() & 255) as u16));
                        } else {
                            updates_main.add(&11_i8.obj());
                            updates_main.add(&Object::from(head_sprite as u16));
                            updates_main.add(&Object::from(shirt_sprite as u16));
                            updates_main.add(&Object::from(pants_sprite as u16));
                            updates_main.add(&Object::from(shield_sprite as u16));
                            updates_main.add(&Object::from(worn_items.at(AppearanceId::SLOT_WEAPON) as u16));
                            updates_main.add(&Object::from(hat_sprite as u16));
                            updates_main.add(&Object::from(body_sprite as u16));
                            updates_main.add(&Object::from(leg_sprite as u16));
                            updates_main.add(&Object::from(glove_colour as u16));
                            updates_main.add(&Object::from(boot_colour as u16));
                            updates_main.add(&Object::from(amulet_sprite as u16));
                        }
                    } else {
                        if is_retro_client {
                            updates_alt.add(&Object::from(player_needing_appearance_update.get_worn_items().len() as i8));
                        } else {
                            updates_main.add(&Object::from(player_needing_appearance_update.get_worn_items().len() as i8));
                        }
                        for i in player_needing_appearance_update.get_worn_items().each() {
                            if is_retro_client {
                                updates_alt.add(&Object::from((AppearanceRetroConverter::convert(i).unwrap() & 255) as u16));
                            } else if is_custom_client {
                                updates_main.add(&Object::from(i as i16));
                            } else {
                                updates_main.add(&Object::from((i & 255) as u16));
                            }
                        }
                    }
                    if is_retro_client {
                        updates_alt.add(&Object::from(appearance.get_hair_colour() as u16));
                        updates_alt.add(&Object::from(appearance.get_top_colour() as u16));
                        updates_alt.add(&Object::from(appearance.get_trouser_colour() as u16));
                        updates_alt.add(&Object::from(appearance.get_skin_colour(player_needing_appearance_update.get_client_limitations().f().max_skin_color.get()) as u16));
                        updates_alt.add(&Object::from(player_needing_appearance_update.get_pk_mode() as i8));
                        updates_alt.add(&Object::from(player_needing_appearance_update.get_combat_level() as i8));
                        updates_alt.add(&Object::from(player_needing_appearance_update.get_skull_type() as i8));
                    } else {
                        updates_main.add(&Object::from(appearance.get_hair_colour() as u16));
                        updates_main.add(&Object::from(appearance.get_top_colour() as u16));
                        updates_main.add(&Object::from(appearance.get_trouser_colour() as u16));
                        updates_main.add(&Object::from(appearance.get_skin_colour(player_needing_appearance_update.get_client_limitations().f().max_skin_color.get()) as u16));
                        updates_main.add(&Object::from(player_needing_appearance_update.get_combat_level() as i8));
                        updates_main.add(&Object::from(player_needing_appearance_update.get_skull_type() as i8));
                    }
                    if is_custom_client {
                        updates_main.add(&0_i8.obj());
                        updates_main.add(&Object::from((if player_needing_appearance_update.state_is_invisible() { 1 } else { 0 }) as i8));
                        updates_main.add(&Object::from((if player_needing_appearance_update.state_is_invulnerable() { 1 } else { 0 }) as i8));
                        updates_main.add(&Object::from(player_needing_appearance_update.get_group_id() as i8));
                        updates_main.add(&player_needing_appearance_update.get_icon().obj());
                    }
                }
                if is_custom_client {
                    let mut player_needing_hp_update: HpUpdate = null();
                    while !({ let given: HpUpdate = players_needing_hp_update.poll(); player_needing_hp_update = given.clone(); given }).is_null() {
                        updates_main.add(&Object::from(player_needing_hp_update.get_index() as i16));
                        updates_main.add(&9_i8.obj());
                        updates_main.add(&Object::from(player_needing_hp_update.get_cur_hits() as i8));
                        updates_main.add(&Object::from(player_needing_hp_update.get_max_hits() as i8));
                    }
                }
                main_struct.f().info.set(updates_main.clone());
                alt_struct.f().info.set(updates_alt.clone());
                if updates_main.size() > 0 {
                    ActionSender::try_finalize_and_send_packet(OpcodeOut::SEND_UPDATE_PLAYERS, &main_struct, player);
                }
                if updates_alt.size() > 0 {
                    ActionSender::try_finalize_and_send_packet(OpcodeOut::SEND_UPDATE_PLAYERS_RETRO, &alt_struct, player);
                }
            }
        }
    }
    pub fn update_game_objects(&self, player_to_update: &Player) {
        let mut changed: bool = false;
        let struct_: GameObjectsUpdateStruct = GameObjectsUpdateStruct::new();
        let object_locs: List<GameObjectLoc> = List::<GameObjectLoc>::new();
        {
            let it_: Iter<GameObject> = player_to_update.get_local_game_objects().iterator();
            while it_.has_next() {
                let o: GameObject = it_.next();
                if !player_to_update.within_grid_range(&o) || o.is_removed() || o.is_invisible_to(player_to_update) {
                    let offset_x: i32 = o.get_x() - player_to_update.get_x();
                    let offset_y: i32 = o.get_y() - player_to_update.get_y();
                    if offset_x > -128 && offset_y > -128 && offset_x < 128 && offset_y < 128 {
                        object_locs.add(&GameObjectLoc::new_int_int_int_int_int(60000, offset_x, offset_y, o.get_direction(), 0));
                        it_.remove_last();
                        changed = true;
                    } else {
                        player_to_update.get_locations_to_clear().add(&o.get_location());
                        it_.remove_last();
                        changed = true;
                    }
                }
            }
        }
        for new_object in player_to_update.get_view_area().get_game_objects_in_view().each() {
            let mut skip_add: bool = new_object.is_removed() || new_object.is_invisible_to(player_to_update) || new_object.get_type() != 0 || player_to_update.get_local_game_objects().contains(&new_object);
            skip_add |= !player_to_update.within4_grid_range(&new_object);
            if skip_add {
                continue;
            }
            let offset_x: i32 = new_object.get_x() - player_to_update.get_x();
            let offset_y: i32 = new_object.get_y() - player_to_update.get_y();
            let new_object_id: i32 = self.retro_rock_converter(player_to_update, &new_object.get_loc());
            object_locs.add(&GameObjectLoc::new_int_int_int_int_int(new_object_id, offset_x, offset_y, new_object.get_direction(), 0));
            player_to_update.get_local_game_objects().add(&new_object);
            changed = true;
        }
        struct_.f().objects.set(object_locs.clone());
        if changed {
            ActionSender::try_finalize_and_send_packet(OpcodeOut::SEND_SCENERY_HANDLER, &struct_, player_to_update);
        }
    }
    pub fn retro_rock_converter(&self, player_to_update: &Player, cur_scenery_loc: &GameObjectLoc) -> i32 {
        let perm_id: i32 = cur_scenery_loc.f().perm_id.get();
        let cur_id: i32 = cur_scenery_loc.f().id.get();
        if cur_id == SceneryId::ROCK_GENERIC.id() {
            if perm_id != SceneryId::ROCK_GENERIC.id() {
            }
        }
        return cur_id;
    }
    pub fn update_ground_items(&self, player_to_update: &Player) {
        let mut changed: bool = false;
        let struct_: GroundItemsUpdateStruct = GroundItemsUpdateStruct::new();
        let item_locs: List<ItemLoc> = List::<ItemLoc>::new();
        {
            let it_: Iter<GroundItem> = player_to_update.get_local_ground_items().iterator();
            while it_.has_next() {
                let ground_item: GroundItem = it_.next();
                let offset_x: i32 = ground_item.get_x() - player_to_update.get_x();
                let offset_y: i32 = ground_item.get_y() - player_to_update.get_y();
                if !player_to_update.within_grid_range(&ground_item) {
                    if offset_x > -128 && offset_y > -128 && offset_x < 128 && offset_y < 128 {
                        item_locs.add(&ItemLoc::new_6(ground_item.get_id(), offset_x, offset_y, ground_item.get_amount(), -1, 0));
                    } else {
                        player_to_update.get_locations_to_clear().add(&ground_item.get_location());
                    }
                    it_.remove_last();
                    changed = true;
                } else if ground_item.is_removed() || ground_item.is_invisible_to_player(player_to_update) {
                    item_locs.add(&ItemLoc::new_6(ground_item.get_id() + 32768, offset_x, offset_y, ground_item.get_amount(), 0, 0));
                    it_.remove_last();
                    changed = true;
                }
            }
        }
        for ground_item in player_to_update.get_view_area().get_items_in_view().each() {
            if !player_to_update.within_grid_range(&ground_item) || ground_item.is_removed() || ground_item.is_invisible_to_player(player_to_update) || player_to_update.get_local_ground_items().contains(&ground_item) {
                continue;
            }
            let offset_x: i32 = ground_item.get_x() - player_to_update.get_x();
            let offset_y: i32 = ground_item.get_y() - player_to_update.get_y();
            item_locs.add(&ItemLoc::new_6(ground_item.get_id(), offset_x, offset_y, ground_item.get_amount(), 0, 0));
            player_to_update.get_local_ground_items().add(&ground_item);
            changed = true;
        }
        struct_.f().objects.set(item_locs.clone());
        if changed {
            ActionSender::try_finalize_and_send_packet(OpcodeOut::SEND_GROUND_ITEM_HANDLER, &struct_, player_to_update);
        }
    }
    pub fn update_wall_objects(&self, player_to_update: &Player) {
        let mut changed: bool = false;
        let struct_: GameObjectsUpdateStruct = GameObjectsUpdateStruct::new();
        let object_locs: List<GameObjectLoc> = List::<GameObjectLoc>::new();
        {
            let it_: Iter<GameObject> = player_to_update.get_local_wall_objects().iterator();
            while it_.has_next() {
                let o: GameObject = it_.next();
                if !player_to_update.within_grid_range(&o) || (o.is_removed() || o.is_invisible_to(player_to_update)) {
                    let offset_x: i32 = o.get_x() - player_to_update.get_x();
                    let offset_y: i32 = o.get_y() - player_to_update.get_y();
                    if offset_x > -128 && offset_y > -128 && offset_x < 128 && offset_y < 128 {
                        it_.remove_last();
                    } else {
                        player_to_update.get_locations_to_clear().add(&o.get_location());
                        it_.remove_last();
                        changed = true;
                    }
                }
            }
        }
        for new_object in player_to_update.get_view_area().get_game_objects_in_view().each() {
            if !player_to_update.within_grid_range(&new_object) || new_object.is_removed() || new_object.is_invisible_to(player_to_update) || new_object.get_type() != 1 || player_to_update.get_local_wall_objects().contains(&new_object) {
                continue;
            }
            let offset_x: i32 = new_object.get_x() - player_to_update.get_x();
            let offset_y: i32 = new_object.get_y() - player_to_update.get_y();
            object_locs.add(&GameObjectLoc::new_int_int_int_int_int(new_object.get_id(), offset_x, offset_y, new_object.get_direction(), 1));
            player_to_update.get_local_wall_objects().add(&new_object);
            changed = true;
        }
        struct_.f().objects.set(object_locs.clone());
        if changed {
            ActionSender::try_finalize_and_send_packet(OpcodeOut::SEND_BOUNDARY_HANDLER, &struct_, player_to_update);
        }
    }
    pub fn send_appearance_keepalive(&self, player: &Player) {
        let struct_: OutgoingNoPayloadStruct = OutgoingNoPayloadStruct::new();
        ActionSender::try_finalize_and_send_packet(OpcodeOut::SEND_APPEARANCE_KEEPALIVE, &struct_, player);
    }
    pub fn send_clear_locations(&self, player: &Player) {
        if player.get_locations_to_clear().size() > 0 {
            let struct_: ClearLocationsStruct = ClearLocationsStruct::new();
            let point_list: List<Point> = List::<Point>::new();
            for point in player.get_locations_to_clear().each() {
                let offset_x: i32 = point.get_x() - player.get_x();
                let offset_y: i32 = point.get_y() - player.get_y();
                point_list.add(&Point::new(offset_x, offset_y));
            }
            player.get_locations_to_clear().clear();
            struct_.f().points.set(point_list.clone());
            ActionSender::try_finalize_and_send_packet(OpcodeOut::SEND_REMOVE_WORLD_ENTITY, &struct_, player);
        }
    }
    pub fn update_world(&self) -> i64 {
        return self.get_server().bench(&Runnable::new({ let this = self.clone(); move || { this.get_server().get_world().run(); } }));
    }
    pub fn update_client(&self, player: &Player) -> i64 {
        return self.get_server().bench(&Runnable::new({ let player = player.clone(); let this = self.clone(); move || {
            this.send_update_packets(&player);
        } }));
    }
    pub fn do_cleanup(&self) -> i64 {
        return self.get_server().bench(&Runnable::new({ let this = self.clone(); move || {
            let world: World = this.get_server().get_world();
            world.get_players().for_each(|x| x.reset_after_update());
            world.get_npcs().for_each(|x| x.reset_after_update());
        } }));
    }
    pub fn execute_walk_to_actions(&self, player: &Player) -> i64 {
        return self.get_server().bench(&Runnable::new({ let player = player.clone(); move || {
            if !player.get_walk_to_action().is_null() {
                if player.get_walk_to_action().should_execute() {
                    player.get_walk_to_action().execute();
                }
            }
        } }));
    }
    pub fn process_npcs(&self) -> i64 {
        return self.get_server().bench(&Runnable::new({ let this = self.clone(); move || {
            let should_update_position: bool = true;
            let npcs: EntityList<Npc> = this.get_server().get_world().get_npcs();
            npcs.for_each(|n: &Npc| {
                let result201: Result<Flow<()>, Throwable> = attempt(|| {
                    if n.is_unregistering() {
                        this.get_server().get_world().unregister_npc(n);
                        return Flow::Return(());
                    }
                    if should_update_position {
                        n.update_position();
                    }
                    Flow::Next
                });
                match result201 {
                    Ok(Flow::Next) => {}
                    Ok(Flow::Return(value)) => {
                        return;
                    }
                    Ok(_) => unreachable!(),
                    Err(thrown) => {
                        {
                            let e = thrown;
                        }
                    }
                }
            });
        } }));
    }
    pub fn process_message_queue(&self, player: &Player) -> i64 {
        return self.get_server().bench(&Runnable::new({ let player = player.clone(); let this = self.clone(); move || {
            let pm: PrivateMessage = player.get_next_private_message();
            if !pm.is_null() {
                let affected_player: Player = this.get_server().get_world().get_player_long(pm.get_friend());
                if !affected_player.is_null() {
                    let block_all: bool = (affected_player.get_settings().get_privacy_setting(PlayerSettings::PRIVACY_BLOCK_PRIVATE_MESSAGES, false) as i32) == PlayerSettingsBlockingMode::All.id();
                    let block_none: bool = (affected_player.get_settings().get_privacy_setting(PlayerSettings::PRIVACY_BLOCK_PRIVATE_MESSAGES, false) as i32) == PlayerSettingsBlockingMode::None.id();
                    if !player.get_social().is_friends_with(affected_player.get_username_hash()) && !player.is_player_mod() {
                        player.message(&s("Unable to send message - player not on your friendlist."));
                    } else if (affected_player.get_social().is_friends_with(player.get_username_hash()) && !block_all || block_none) && !affected_player.get_social().is_ignoring(player.get_username_hash()) || player.is_mod() {
                        ActionSender::send_private_message_sent(&player, affected_player.get_username_hash(), &pm.get_message(), false);
                        ActionSender::send_private_message_received(&affected_player, &player, &pm.get_message(), false);
                    } else {
                        player.player_server_message(MessageType::PRIVATE_SEND, &cat!("@cya@", DataConversions::hash_to_username(pm.get_friend()), " is offline or has privacy mode enabled"));
                    }
                } else {
                    if pm.get_friend() >= 0_i64 {
                        let result101: Result<Flow<()>, Throwable> = attempt(|| {
                            let friend_id: i32 = player.get_world().get_server().get_database().player_id_from_username(&DataConversions::hash_to_username(pm.get_friend()));
                            if player.get_world().get_server().get_database().player_exists(friend_id) {
                                player.player_server_message(MessageType::PRIVATE_SEND, &cat!("@cya@", DataConversions::hash_to_username(pm.get_friend()), " is offline or has privacy mode enabled"));
                            }
                            Flow::Next
                        });
                        match result101 {
                            Ok(Flow::Next) => {}
                            Ok(_) => unreachable!(),
                            Err(thrown) => {
                                {
                                    let e = thrown;
                                }
                            }
                        }
                    }
                }
            }
            if player.requires_offer_update() {
                ActionSender::send_trade_items(&player);
                player.set_requires_offer_update(false);
            }
        } }));
    }
    pub fn move_player(&self, player: &Player) -> i64 {
        return self.get_server().bench(&Runnable::new({ let player = player.clone(); move || {
            if player.is_unregistering() && player.is_logged_in() {
                return;
            }
            player.update_position();
            if player.get_update_flags().has_appearance_changed() {
                player.inc_appearance_id();
            }
        } }));
    }
    pub fn execute_pidless_catching(&self) -> i64 {
        return self.get_server().bench(&Runnable::new({ let this = self.clone(); move || {
            for player in this.get_server().get_world().get_players().each() {
                if !player.get_walk_to_action().is_null() && player.get_walk_to_action().is_pv_p_attack() && player.get_walk_to_action().should_execute() {
                    this.get_server().guard_player(&player, &s("pidless catching"), &Runnable::new({ let it = player.get_walk_to_action(); move || it.execute() }));
                }
            }
        } }));
    }
}
