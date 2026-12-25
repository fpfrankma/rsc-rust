// Translated from com.openrsc.server.model.world.World by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub World(WorldFields): Obj, "com.openrsc.server.model.world.World" [SimpleSubscriber] {
        avatar_generator: AvatarGenerator,
        telegrab_enabled: bool,
        members_wild_start: i32,
        members_wild_max: i32,
        god_spells_start: i32,
        god_spells_max: i32,
        event_chest_radius: i32,
        event_chest: GameObject,
        server: Server,
        region_manager: RegionManager,
        npcs: EntityList<Npc>,
        players: EntityList<Player>,
        max_bank_size: i32,
        quests: List<QuestInterface>,
        minigames: List<MiniGameInterface>,
        shops: List<Shop>,
        party_manager: PartyManager,
        clan_manager: ClanManager,
        market: Market,
        world_loader: WorldLoader,
        scenery_locs: Map<Point, Option<i32>>,
        fishing_trawler: Map<FishingTrawlerTrawlerBoat, FishingTrawler>,
        player_under_attack_map: Map<Player, Option<bool>>,
        npc_under_attack_map: Map<Npc, Option<bool>>,
        global_message_queue: List<GlobalMessage>,
        npc_drops: NpcDrops,
        snapshots: List<Snapshot>,
    }
    methods {
        SIMPLE_SUBSCRIBER_UPDATE_OBJECT: fn(&Obj, &Object) = |this, ctx| World::of(this).update_object(&ctx.cast());
    }
}

impl World {
    #[allow(non_snake_case)]
    pub fn attachment() -> &'static Field<AttributeKey<ConnectionAttachment>> {
        static_field!(AttributeKey<ConnectionAttachment> = AttributeKey::value_of(&s("conn-attachment")))
    }
    pub fn get_snapshots(&self) -> List<Snapshot> {
        return self.f().snapshots.get();
    }
    pub fn add_entry_to_snapshots(&self, snapshot: &Snapshot) {
        self.get_snapshots().offer_first(snapshot);
    }
    pub fn count_npcs(&self) -> i32 {
        return self.get_npcs().size();
    }
    pub fn delayed_remove_object(&self, object: &GameObject, delay: i32) {
        self.get_server().get_game_event_handler().add(&WorldSingleEvent1::new(self, object, self, &null(), delay, &s("Delayed Remove Object")));
    }
    pub fn delayed_spawn_object_3(&self, loc: &GameObjectLoc, respawn_time: i32, force_full_block: bool) {
        self.get_server().get_game_event_handler().add(&WorldSingleEvent2::new(self, loc, force_full_block, self, &null(), respawn_time, &s("Delayed Spawn Object")));
    }
    pub fn delayed_spawn_object(&self, loc: &GameObjectLoc, respawn_time: i32) {
        self.delayed_spawn_object_3(loc, respawn_time, false);
    }
    pub fn get_npc(&self, idx: i32) -> Npc {
        let result1: Result<Flow<Npc>, Throwable> = attempt(|| {
            return Flow::Return(self.get_npcs().get(idx));
            Flow::Next
        });
        match result1 {
            Ok(Flow::Next) => {}
            Ok(Flow::Return(value)) => {
                return value;
            }
            Ok(_) => unreachable!(),
            Err(thrown) => {
                {
                    let e = thrown;
                    return null();
                }
            }
        }
        unreachable!()
    }
    pub fn get_npc_5(&self, id: i32, min_x: i32, max_x: i32, min_y: i32, max_y: i32) -> Npc {
        for npc in self.get_npcs().each() {
            let exists: bool = !npc.is_removed() && !npc.is_respawning();
            if npc.get_id() == id && npc.get_x() >= min_x && npc.get_x() <= max_x && npc.get_y() >= min_y && npc.get_y() <= max_y && exists {
                return npc.clone();
            }
        }
        return null();
    }
    pub fn get_npc_by_id(&self, id: i32) -> Npc {
        for npc in self.get_npcs().each() {
            if npc.get_id() == id {
                return npc.clone();
            }
        }
        return null();
    }
    pub fn get_npc_by_uuid(&self, id: Uuid) -> Npc {
        for npc in self.get_npcs().each() {
            if npc.get_uuid().equals(&id) {
                return npc.clone();
            }
        }
        return null();
    }
    pub fn get_npcs(&self) -> EntityList<Npc> {
        return self.f().npcs.get();
    }
    pub fn get_player(&self, idx: i32) -> Player {
        return self.f().players.get().get(idx);
    }
    pub fn get_player_long(&self, username_hash: i64) -> Player {
        return self.f().players.get().get_player_by_hash(username_hash);
    }
    pub fn remove_player(&self, username_hash: i64) -> Player {
        return self.f().players.get().remove_player_by_hash(username_hash);
    }
    pub fn get_player_by_uuid(&self, uuid: Uuid) -> Player {
        for player in self.get_players().each() {
            if player.get_uuid().equals(&uuid) {
                return player.clone();
            }
        }
        return null();
    }
    pub fn get_players(&self) -> EntityList<Player> {
        return self.f().players.get();
    }
    pub fn get_random_player(&self) -> Player {
        if !self.f().players.get().is_empty() {
            let indices: List<Option<i32>> = List::<Option<i32>>::new_collection(&self.f().players.get().indices().list());
            let random_index: i32 = (Math::random() * (indices.size() as f64)) as i32;
            return self.f().players.get().get(indices.get(random_index).unwrap());
        }
        return null();
    }
    pub fn get_next_player(&self, pid: i32, exclude_pid: i32) -> Player {
        if !self.f().players.get().is_empty() {
            let indices: List<Option<i32>> = List::<Option<i32>>::new_collection(&self.f().players.get().indices().list());
            {
                let mut pid_search: i32 = pid;
                while pid_search < pid + self.get_server().get_config().f().max_players.get() {
                    let pid_search_mod: i32 = pid_search % self.get_server().get_config().f().max_players.get();
                    if indices.contains(&Some(pid_search_mod)) && pid_search_mod != exclude_pid {
                        return self.f().players.get().get(pid_search_mod);
                    }
                    pid_search += 1;
                }
            }
        }
        return null();
    }
    pub fn get_quest(&self, q: i32) -> QuestInterface {
        for quest in self.get_quests().each() {
            if quest.get_quest_id() == q {
                return quest.clone();
            }
        }
        throw(Throwable::new("IllegalArgumentException", &s("No quest found").obj().text()));
        unreachable!()
    }
    pub fn get_mini_game(&self, m: i32) -> MiniGameInterface {
        for minigame in self.get_mini_games().each() {
            if minigame.get_mini_game_id() == m {
                return minigame.clone();
            }
        }
        throw(Throwable::new("IllegalArgumentException", &s("No mini-game found").obj().text()));
        unreachable!()
    }
    pub fn get_quests(&self) -> List<QuestInterface> {
        return self.f().quests.get();
    }
    pub fn get_mini_games(&self) -> List<MiniGameInterface> {
        return self.f().minigames.get();
    }
    pub fn get_shops(&self) -> List<Shop> {
        return self.f().shops.get();
    }
    pub fn has_npc(&self, n: &Npc) -> bool {
        return self.get_npcs().contains(n);
    }
    pub fn register_game_object(&self, o: &GameObject) {
        let object_coordinates: Point = Point::location(o.get_loc().get_x(), o.get_loc().get_y());
        let colliding_game_object: GameObject = self.get_region_manager().get_region(&object_coordinates).get_game_object_2(&object_coordinates, &null());
        let colliding_wall_object: GameObject = self.get_region_manager().get_region(&object_coordinates).get_wall_game_object(&object_coordinates, o.get_loc().get_direction());
        if !colliding_game_object.is_null() && o.get_type() == 0 {
            self.unregister_game_object(&colliding_game_object);
        }
        if !colliding_wall_object.is_null() && o.get_type() == 1 {
            self.unregister_game_object(&colliding_wall_object);
        }
        o.set_location(&Point::location(o.get_loc().get_x(), o.get_loc().get_y()));
        let dir: i32 = o.get_direction();
        if o.get_id() == 1147 {
            return;
        }
        match o.get_game_object_type().checked() {
            GameObjectType::SCENERY => {
                if o.get_game_object_def().get_type() != 1 && o.get_game_object_def().get_type() != 2 {
                    return;
                }
                let mut width: i32 = 0;
                let mut height: i32 = 0;
                if dir == 0 || dir == 4 {
                    width = o.get_game_object_def().get_width();
                    height = o.get_game_object_def().get_height();
                } else {
                    height = o.get_game_object_def().get_width();
                    width = o.get_game_object_def().get_height();
                }
                {
                    let mut x: i32 = o.get_x();
                    while x < o.get_x() + width {
                        {
                            let mut y: i32 = o.get_y();
                            while y < o.get_y() + height {
                                if self.is_projectile_clip_allowed(o) {
                                    self.handle_projectile_clip_allowance(x, y, dir, o.get_type(), o.get_game_object_def().get_type(), -1);
                                }
                                if o.get_game_object_def().get_type() == 1 {
                                    self.get_tile_2(x, y).f().traversal_mask.set(((self.get_tile_2(x, y).f().traversal_mask.get() as i32) | (CollisionFlag::FULL_BLOCK_C)) as i8);
                                } else if dir == 0 {
                                    self.get_tile_2(x, y).f().traversal_mask.set(((self.get_tile_2(x, y).f().traversal_mask.get() as i32) | (CollisionFlag::WALL_EAST)) as i8);
                                    if !self.get_tile_2(x - 1, y).is_null() {
                                        self.get_tile_2(x - 1, y).f().traversal_mask.set(((self.get_tile_2(x - 1, y).f().traversal_mask.get() as i32) | (CollisionFlag::WALL_WEST)) as i8);
                                    }
                                } else if dir == 2 {
                                    self.get_tile_2(x, y).f().traversal_mask.set(((self.get_tile_2(x, y).f().traversal_mask.get() as i32) | (CollisionFlag::WALL_SOUTH)) as i8);
                                    if !self.get_tile_2(x, y + 1).is_null() {
                                        self.get_tile_2(x, y + 1).f().traversal_mask.set(((self.get_tile_2(x, y + 1).f().traversal_mask.get() as i32) | (CollisionFlag::WALL_NORTH)) as i8);
                                    }
                                } else if dir == 4 {
                                    self.get_tile_2(x, y).f().traversal_mask.set(((self.get_tile_2(x, y).f().traversal_mask.get() as i32) | (CollisionFlag::WALL_WEST)) as i8);
                                    if !self.get_tile_2(x + 1, y).is_null() {
                                        self.get_tile_2(x + 1, y).f().traversal_mask.set(((self.get_tile_2(x + 1, y).f().traversal_mask.get() as i32) | (CollisionFlag::WALL_EAST)) as i8);
                                    }
                                } else if dir == 6 {
                                    self.get_tile_2(x, y).f().traversal_mask.set(((self.get_tile_2(x, y).f().traversal_mask.get() as i32) | (CollisionFlag::WALL_NORTH)) as i8);
                                    if !self.get_tile_2(x, y - 1).is_null() {
                                        self.get_tile_2(x, y - 1).f().traversal_mask.set(((self.get_tile_2(x, y - 1).f().traversal_mask.get() as i32) | (CollisionFlag::WALL_SOUTH)) as i8);
                                    }
                                }
                                y += 1;
                            }
                        }
                        x += 1;
                    }
                }
            }
            GameObjectType::BOUNDARY => {
                if o.get_door_def().get_door_type() != 1 {
                    return;
                }
                let x: i32 = o.get_x();
                let y: i32 = o.get_y();
                if self.is_projectile_clip_allowed(o) {
                    self.handle_projectile_clip_allowance(x, y, dir, o.get_type(), -1, o.get_door_def().get_door_type());
                }
                if dir == 0 {
                    self.get_tile_2(x, y).f().traversal_mask.set(((self.get_tile_2(x, y).f().traversal_mask.get() as i32) | (CollisionFlag::WALL_NORTH)) as i8);
                    if !self.get_tile_2(x, y - 1).is_null() {
                        self.get_tile_2(x, y - 1).f().traversal_mask.set(((self.get_tile_2(x, y - 1).f().traversal_mask.get() as i32) | (CollisionFlag::WALL_SOUTH)) as i8);
                    }
                } else if dir == 1 {
                    self.get_tile_2(x, y).f().traversal_mask.set(((self.get_tile_2(x, y).f().traversal_mask.get() as i32) | (CollisionFlag::WALL_EAST)) as i8);
                    if !self.get_tile_2(x - 1, y).is_null() {
                        self.get_tile_2(x - 1, y).f().traversal_mask.set(((self.get_tile_2(x - 1, y).f().traversal_mask.get() as i32) | (CollisionFlag::WALL_WEST)) as i8);
                    }
                } else if dir == 2 {
                    self.get_tile_2(x, y).f().traversal_mask.set(((self.get_tile_2(x, y).f().traversal_mask.get() as i32) | (CollisionFlag::FULL_BLOCK_A)) as i8);
                } else if dir == 3 {
                    self.get_tile_2(x, y).f().traversal_mask.set(((self.get_tile_2(x, y).f().traversal_mask.get() as i32) | (CollisionFlag::FULL_BLOCK_B)) as i8);
                }
            }
            _ => {}
        }
    }
    pub fn is_projectile_clip_allowed(&self, o: &GameObject) -> bool {
        for s_ in Constants::objectsProjectileClipAllowed().get().each() {
            if o.get_type() == 0 {
                if !o.get_game_object_def().get_name().equals_ignore_case(&s("tree")) {
                    if o.get_game_object_def().get_height() == 1 && o.get_game_object_def().get_width() == 1 && !o.get_game_object_def().get_name().to_lower_case().equals_ignore_case(&s("chest")) {
                        return true;
                    }
                }
                if o.get_game_object_def().get_name().to_lower_case().equals_ignore_case(&s_) {
                    return true;
                }
            } else if o.get_type() == 1 {
                if o.get_door_def().get_name().to_lower_case().equals_ignore_case(&s_) {
                    return true;
                }
            }
        }
        return false;
    }
    pub fn handle_projectile_clip_allowance(&self, x: i32, y: i32, dir: i32, type_: i32, object_type: i32, door_type: i32) {
        self.get_tile_2(x, y).f().projectile_allowed.set(true);
        if type_ == 0 && object_type == 1 || type_ == 1 && door_type != 1 {
            return;
        }
        if dir == 0 && !self.get_tile_2(x - 1, y).is_null() {
            self.get_tile_2(x - 1, y).f().projectile_allowed.set(true);
        } else if dir == 2 && !self.get_tile_2(x, y + 1).is_null() {
            self.get_tile_2(x, y + 1).f().projectile_allowed.set(true);
        } else if dir == 4 && !self.get_tile_2(x + 1, y).is_null() {
            self.get_tile_2(x + 1, y).f().projectile_allowed.set(true);
        } else if dir == 6 && !self.get_tile_2(x, y - 1).is_null() {
            self.get_tile_2(x, y - 1).f().projectile_allowed.set(true);
        }
    }
    pub fn reset_projectile_allowance(&self, x: i32, y: i32, dir: i32, type_: i32, object_type: i32, door_type: i32) {
        let mut tile: TileValue = self.get_tile_2(x, y);
        tile.f().projectile_allowed.set(tile.f().original_projectile_allowed.get());
        if type_ == 0 && object_type == 1 || type_ == 1 && door_type != 1 {
            return;
        }
        if dir == 0 && !self.get_tile_2(x - 1, y).is_null() {
            tile = self.get_tile_2(x - 1, y);
        } else if dir == 2 && !self.get_tile_2(x, y + 1).is_null() {
            tile = self.get_tile_2(x, y + 1);
        } else if dir == 4 && !self.get_tile_2(x + 1, y).is_null() {
            tile = self.get_tile_2(x + 1, y);
        } else if dir == 6 && !self.get_tile_2(x, y - 1).is_null() {
            tile = self.get_tile_2(x, y - 1);
        }
        tile.f().projectile_allowed.set(tile.f().original_projectile_allowed.get());
    }
    pub fn register_item(&self, i: &GroundItem) {
        self.register_item_2(i, 640 * 200);
    }
    pub fn register_item_2(&self, i: &GroundItem, delay_time: i32) {
        let result1: Result<Flow<()>, Throwable> = attempt(|| {
            if i.get_loc().is_null() {
                self.get_server().get_game_event_handler().add(&WorldSingleEvent3::new(self, i, self, &null(), delay_time, &s("Register Item")));
            }
            Flow::Next
        });
        match result1 {
            Ok(Flow::Next) => {}
            Ok(_) => unreachable!(),
            Err(thrown) => {
                {
                    let e = thrown;
                    i.remove();
                }
            }
        }
    }
    pub fn register_npc(&self, n: &Npc) -> Npc {
        let npc: NPCLoc = n.get_loc();
        if npc.f().start_x.get() < npc.f().min_x.get() || npc.f().start_x.get() > npc.f().max_x.get() || npc.f().start_y.get() < npc.f().min_y.get() || npc.f().start_y.get() > npc.f().max_y.get() || (self.get_tile_2(npc.f().start_x.get(), npc.f().start_y.get()).f().overlay.get() as i32) & 64 != 0 {
        }
        self.get_npcs().add(n);
        return n.clone();
    }
    pub fn register_player(&self, player: &Player) -> bool {
        if !self.get_players().contains(player) {
            player.set_busy(false);
            self.get_players().add(player);
            player.update_region();
            self.get_server().get_game_logger().run_1(&PlayerOnlineFlagQuery::new_4(&self.get_server(), player.get_database_id(), &player.get_current_ip(), true));
            for other in self.get_players().each() {
                other.get_social().alert_of_login(player);
            }
            self.get_clan_manager().check_and_attach_to_clan(player);
            self.get_party_manager().check_and_attach_to_party(player);
            if player.get_cache().has_key(&s("skull_remaining")) && player.get_cache().get_long(&s("skull_remaining")) > 0 {
                player.add_skull(player.get_cache().get_long(&s("skull_remaining")));
                player.set_skull_timer(player.get_cache().get_long(&s("skull_remaining")));
            }
            if player.get_cache().has_key(&s("charge_remaining")) && player.get_cache().get_long(&s("charge_remaining")) > 0 {
                player.add_charge(player.get_cache().get_long(&s("charge_remaining")));
                player.set_charge_timer(player.get_cache().get_long(&s("charge_remaining")));
            }
            return true;
        }
        return false;
    }
    pub fn register_quest(&self, quest: &QuestInterface) {
        if quest.get_quest_name().is_null() {
            throw(Throwable::new("IllegalArgumentException", &s("Quest name cannot be null").obj().text()));
        } else if quest.get_quest_name().length() > 40 {
            throw(Throwable::new("IllegalArgumentException", &s("Quest name cannot be longer then 40 characters").obj().text()));
        }
        for q in self.get_quests().each() {
            if q.get_quest_id() == quest.get_quest_id() {
                throw(Throwable::new("IllegalArgumentException", &s("Quest ID must be unique").obj().text()));
            }
        }
        if quest.get_quest_id() > ServerConstantsQuests::LEGENDS_QUEST {
            return;
        }
        self.get_quests().add(quest);
    }
    pub fn register_mini_game(&self, minigame: &MiniGameInterface) {
        if minigame.get_mini_game_name().is_null() {
            throw(Throwable::new("IllegalArgumentException", &s("Minigame name cannot be null").obj().text()));
        } else if minigame.get_mini_game_name().length() > 40 {
            throw(Throwable::new("IllegalArgumentException", &s("Minigame name cannot be longer then 40 characters").obj().text()));
        }
        for m in self.get_mini_games().each() {
            if m.get_mini_game_id() == minigame.get_mini_game_id() {
                throw(Throwable::new("IllegalArgumentException", &s("MiniGame ID must be unique").obj().text()));
            }
        }
        self.get_mini_games().add(minigame);
    }
    pub fn replace_game_object(&self, old: &GameObject, _new: &GameObject) {
        self.unregister_game_object(old);
        self.register_game_object(_new);
    }
    pub fn send_killed_update(&self, killed_hash: i64, killer_hash: i64, type_: i32) {
        for player in self.get_players().each() {
            ActionSender::send_kill_update(&player, killed_hash, killer_hash, type_);
        }
    }
    pub fn send_mod_announcement(&self, string: &Str) {
        for player in self.get_players().each() {
            if player.is_mod() {
                player.message(&cat!("[@cya@SERVER@whi@]: ", string));
            }
        }
    }
    pub fn send_world_announcement(&self, msg: &Str) {
    }
    pub fn send_world_message(&self, msg: &Str) {
        for player in self.get_players().each() {
            player.player_server_message(MessageType::QUEST, msg);
        }
    }
    pub fn unregister_game_object(&self, o: &GameObject) {
        o.remove();
        let dir: i32 = o.get_direction();
        match o.get_game_object_type().checked() {
            GameObjectType::SCENERY => {
                if o.get_game_object_def().get_type() != 1 && o.get_game_object_def().get_type() != 2 {
                    return;
                }
                let mut width: i32 = 0;
                let mut height: i32 = 0;
                if dir == 0 || dir == 4 {
                    width = o.get_game_object_def().get_width();
                    height = o.get_game_object_def().get_height();
                } else {
                    height = o.get_game_object_def().get_width();
                    width = o.get_game_object_def().get_height();
                }
                {
                    let mut x: i32 = o.get_x();
                    while x < o.get_x() + width {
                        {
                            let mut y: i32 = o.get_y();
                            while y < o.get_y() + height {
                                if self.is_projectile_clip_allowed(o) {
                                    self.reset_projectile_allowance(x, y, dir, o.get_type(), o.get_game_object_def().get_type(), -1);
                                }
                                if o.get_game_object_def().get_type() == 1 {
                                    self.get_tile_2(x, y).f().traversal_mask.set(((self.get_tile_2(x, y).f().traversal_mask.get() as i32) & (65471)) as i8);
                                } else if dir == 0 {
                                    self.get_tile_2(x, y).f().traversal_mask.set(((self.get_tile_2(x, y).f().traversal_mask.get() as i32) & (65533)) as i8);
                                    self.get_tile_2(x - 1, y).f().traversal_mask.set(((self.get_tile_2(x - 1, y).f().traversal_mask.get() as i32) & (65535 - 8)) as i8);
                                } else if dir == 2 {
                                    self.get_tile_2(x, y).f().traversal_mask.set(((self.get_tile_2(x, y).f().traversal_mask.get() as i32) & (65531)) as i8);
                                    self.get_tile_2(x, y + 1).f().traversal_mask.set(((self.get_tile_2(x, y + 1).f().traversal_mask.get() as i32) & (65535 - 1)) as i8);
                                } else if dir == 4 {
                                    self.get_tile_2(x, y).f().traversal_mask.set(((self.get_tile_2(x, y).f().traversal_mask.get() as i32) & (65527)) as i8);
                                    self.get_tile_2(x + 1, y).f().traversal_mask.set(((self.get_tile_2(x + 1, y).f().traversal_mask.get() as i32) & (65535 - 2)) as i8);
                                } else if dir == 6 {
                                    self.get_tile_2(x, y).f().traversal_mask.set(((self.get_tile_2(x, y).f().traversal_mask.get() as i32) & (65534)) as i8);
                                    self.get_tile_2(x, y - 1).f().traversal_mask.set(((self.get_tile_2(x, y - 1).f().traversal_mask.get() as i32) & (65535 - 4)) as i8);
                                }
                                y += 1;
                            }
                        }
                        x += 1;
                    }
                }
            }
            GameObjectType::BOUNDARY => {
                if o.get_door_def().get_door_type() != 1 {
                    return;
                }
                let x: i32 = o.get_x();
                let y: i32 = o.get_y();
                if self.is_projectile_clip_allowed(o) {
                    self.reset_projectile_allowance(x, y, dir, o.get_type(), -1, o.get_door_def().get_door_type());
                }
                if dir == 0 {
                    self.get_tile_2(x, y).f().traversal_mask.set(((self.get_tile_2(x, y).f().traversal_mask.get() as i32) & (65534)) as i8);
                    self.get_tile_2(x, y - 1).f().traversal_mask.set(((self.get_tile_2(x, y - 1).f().traversal_mask.get() as i32) & (65535 - 4)) as i8);
                } else if dir == 1 {
                    self.get_tile_2(x, y).f().traversal_mask.set(((self.get_tile_2(x, y).f().traversal_mask.get() as i32) & (65533)) as i8);
                    self.get_tile_2(x - 1, y).f().traversal_mask.set(((self.get_tile_2(x - 1, y).f().traversal_mask.get() as i32) & (65535 - 8)) as i8);
                } else if dir == 2 {
                    self.get_tile_2(x, y).f().traversal_mask.set(((self.get_tile_2(x, y).f().traversal_mask.get() as i32) & (65519)) as i8);
                } else if dir == 3 {
                    self.get_tile_2(x, y).f().traversal_mask.set(((self.get_tile_2(x, y).f().traversal_mask.get() as i32) & (65503)) as i8);
                }
            }
            _ => {}
        }
    }
    pub fn get_next_global_message(&self) -> GlobalMessage {
        return self.f().global_message_queue.get().poll();
    }
    pub fn add_global_message(&self, private_message: &GlobalMessage) {
        self.get_global_message_queue().add(private_message);
    }
    pub fn unregister_item(&self, i: &GroundItem) {
        i.remove();
    }
    pub fn unregister_npc(&self, n: &Npc) {
        if self.has_npc(n) {
            self.get_npcs().remove(n);
        }
        n.super_remove();
    }
    pub fn unregister_player(&self, player: &Player) {
        let result1: Result<Flow<()>, Throwable> = attempt(|| {
            if !self.get_server().get_login_executor().is_null() {
                let result2: Result<Flow<()>, Throwable> = attempt(|| {
                    if !self.f().avatar_generator.get().is_null() {
                        self.f().avatar_generator.get().generate_avatar(player.get_database_id(), &player.get_settings().get_appearance(), &player.get_worn_items());
                    }
                    Flow::Next
                });
                match result2 {
                    Ok(Flow::Next) => {}
                    Ok(_) => unreachable!(),
                    Err(thrown) => {
                        {
                            let e = thrown;
                        }
                    }
                }
            }
            player.reset_scenery_morph();
            player.logout();
            if player.get_channel().is_null() {
            }
            self.get_server().get_packet_filter().remove_logged_in_player(&player.get_current_ip(), Some(player.get_username_hash()));
            player.get_world().get_server().get_game_event_handler().add(&WorldDelayedEvent1::new(self, player, &player.get_world(), &null(), 2500, &s("Free channel memory")));
            Flow::Next
        });
        match result1 {
            Ok(Flow::Next) => {}
            Ok(_) => unreachable!(),
            Err(thrown) => {
                {
                    let e = thrown;
                }
            }
        }
    }
    pub fn within_world(&self, x: i32, y: i32) -> bool {
        return self.get_region_manager().within_world(x, y);
    }
    pub fn get_tile_2(&self, x: i32, y: i32) -> TileValue {
        return self.get_region_manager().get_tile_2(x, y);
    }
    pub fn get_tile(&self, point: &Point) -> TileValue {
        return self.get_region_manager().get_tile(point);
    }
    pub fn can_yield(&self, item: &Item) -> bool {
        let not_yieldable: bool = 1289 < item.get_catalog_id();
        return !not_yieldable;
    }
    pub fn get_fishing_trawler_trawlerboat(&self, boat: FishingTrawlerTrawlerBoat) -> FishingTrawler {
        let mut trawler_instance: FishingTrawler = self.f().fishing_trawler.get().get(&boat);
        if !trawler_instance.is_null() && !trawler_instance.should_remove() {
            return trawler_instance.clone();
        } else {
            trawler_instance = FishingTrawler::new(self, boat);
            trawler_instance.register(&self.up());
            self.f().fishing_trawler.get().put(&boat, &trawler_instance);
            self.get_server().get_game_event_handler().add(&trawler_instance);
            return trawler_instance.clone();
        }
        unreachable!()
    }
    pub fn get_fishing_trawler(&self, player: &Player) -> FishingTrawler {
        if !self.f().fishing_trawler.get().get(&FishingTrawlerTrawlerBoat::EAST).is_null() && self.f().fishing_trawler.get().get(&FishingTrawlerTrawlerBoat::EAST).get_players().contains(player) {
            return self.f().fishing_trawler.get().get(&FishingTrawlerTrawlerBoat::EAST);
        }
        if !self.f().fishing_trawler.get().get(&FishingTrawlerTrawlerBoat::WEST).is_null() && self.f().fishing_trawler.get().get(&FishingTrawlerTrawlerBoat::WEST).get_players().contains(player) {
            return self.f().fishing_trawler.get().get(&FishingTrawlerTrawlerBoat::WEST);
        }
        return null();
    }
    pub fn update_object(&self, ctx: &FishingTrawler) {
        if !ctx.is_null() && ctx.get_players().size() == 0 {
            self.f().fishing_trawler.get().remove(&ctx.get_boat());
        }
    }
    pub fn produce_under_attack_player(&self, player: &Player) {
        self.get_players_under_attack().put(player, &Some(true));
    }
    pub fn produce_under_attack(&self, n: &Npc) {
        self.get_npcs_under_attack().put(n, &Some(true));
    }
    pub fn check_under_attack(&self, player: &Player) -> bool {
        return self.get_players_under_attack().get_or_default(player, &Some(false)).unwrap();
    }
    pub fn release_under_attack_player(&self, player: &Player) {
        if self.get_players_under_attack().contains_key(player) {
            self.get_players_under_attack().remove(player);
        }
    }
    pub fn release_under_attack(&self, n: &Npc) {
        if self.get_npcs_under_attack().contains_key(n) {
            self.get_npcs_under_attack().remove(n);
        }
    }
    pub fn get_players_under_attack(&self) -> Map<Player, Option<bool>> {
        return self.f().player_under_attack_map.get();
    }
    pub fn get_npcs_under_attack(&self) -> Map<Npc, Option<bool>> {
        return self.f().npc_under_attack_map.get();
    }
    pub fn get_world_loader(&self) -> WorldLoader {
        return self.f().world_loader.get();
    }
    pub fn get_server(&self) -> Server {
        return self.f().server.get();
    }
    pub fn get_region_manager(&self) -> RegionManager {
        return self.f().region_manager.get();
    }
    pub fn get_market(&self) -> Market {
        return self.f().market.get();
    }
    pub fn get_party_manager(&self) -> PartyManager {
        return self.f().party_manager.get();
    }
    pub fn get_clan_manager(&self) -> ClanManager {
        return self.f().clan_manager.get();
    }
    pub fn is_telegrab_enabled(&self) -> bool {
        return self.f().telegrab_enabled.get();
    }
    pub fn get_global_message_queue(&self) -> List<GlobalMessage> {
        return self.f().global_message_queue.get();
    }
    pub fn add_scenery_loc(&self, point: &Point, id: Option<i32>) {
        self.f().scenery_locs.get().put(point, &id);
    }
    pub fn get_scenery_loc(&self, point: &Point) -> Option<i32> {
        return self.f().scenery_locs.get().get_or_default(point, &Some(-1));
    }
    pub fn run(&self) {
    }
    pub fn get_max_bank_size(&self) -> i32 {
        return self.f().max_bank_size.get();
    }
    pub fn process_global_message_queue(&self) -> i64 {
        return self.get_server().bench(&Runnable::new({ let this = self.clone(); move || {
            let mut gm: GlobalMessage = null();
            while !({ let given: GlobalMessage = this.get_server().get_world().get_next_global_message(); gm = given.clone(); given }).is_null() {
                for player in this.get_players().each() {
                    if player.same(&gm.get_player()) {
                        if player.get_cache().has_key(&s("private_message_global")) {
                            ActionSender::send_private_message_sent(&gm.get_player(), -1_i64, &gm.get_message(), true);
                        } else {
                            ActionSender::send_message_6(&player, &null(), MessageType::QUEST, &this.format_global_quest_message(&gm, &player), 0, &s(""));
                        }
                    } else {
                        if !player.get_block_global_friend().unwrap() {
                            let block_none: bool = (player.get_settings().get_privacy_setting(PlayerSettings::PRIVACY_BLOCK_PRIVATE_MESSAGES, false) as i32) == PlayerSettingsBlockingMode::None.id();
                            let block_non_friend: bool = (player.get_settings().get_privacy_setting(PlayerSettings::PRIVACY_BLOCK_PRIVATE_MESSAGES, false) as i32) == PlayerSettingsBlockingMode::NonFriends.id();
                            if (block_none || block_non_friend) && !player.get_social().is_ignoring(gm.get_player().get_username_hash()) || gm.get_player().is_mod() {
                                if player.get_cache().has_key(&s("private_message_global")) {
                                    ActionSender::send_private_message_received(&player, &gm.get_player(), &gm.get_message(), true);
                                } else {
                                    ActionSender::send_message_6(&player, &null(), MessageType::QUEST, &this.format_global_quest_message(&gm, &player), 0, &s(""));
                                }
                            }
                        }
                    }
                }
            }
        } }));
    }
    pub fn format_global_quest_message(&self, gm: &GlobalMessage, player_sent_to: &Player) -> Str {
        let return_message: StringBuilder = StringBuilder::new();
        let mut global_message_color: Str = s("@cya@");
        if player_sent_to.get_cache().has_key(&s("global_message_color")) {
            global_message_color = player_sent_to.get_cache().get_string(&s("global_message_color"));
        }
        return_message.append(&global_message_color);
        return_message.append("Global$");
        let group_prefix: Str = Group::get_global_message_name(gm.get_player().get_group_id());
        if !group_prefix.equals(&s("")) {
            return_message.append("@ora@[");
            if gm.get_player().get_group_id() == Group::PLAYER_MOD {
                return_message.append("@whi@");
            } else {
                return_message.append("@yel@");
            }
            return_message.append(&group_prefix);
            return_message.append("@ora@]");
        } else {
            return_message.append("@ora@");
        }
        return_message.append("[@gre@");
        return_message.append(&gm.get_player().get_username());
        return_message.append("@ora@]: ");
        return_message.append(&global_message_color);
        return_message.append(&gm.get_message().replace_all(&s("~...~"), &s("")));
        return return_message.text();
    }
}

class! {
    pub WorldSingleEvent1(WorldSingleEvent1Fields): SingleEvent, "com.openrsc.server.model.world.World$1" [] {
        outer: World,
        c_object: GameObject,
    }
    methods {
        SINGLE_EVENT_ACTION: fn(&Obj) = |this| WorldSingleEvent1::of(this).action();
    }
}

impl WorldSingleEvent1 {
    pub fn new(outer: &World, c_object: &GameObject, world: &World, owner: &Player, delay: i32, descriptor: &Str) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.f().c_object.set(c_object.clone());
        this.init(world, owner, delay, descriptor);
        this
    }
    pub fn init(&self, world: &World, owner: &Player, delay: i32, descriptor: &Str) {
        SingleEvent::init(self, world, owner, delay, descriptor);
    }
    pub fn action(&self) {
        self.f().outer.get().unregister_game_object(&self.f().c_object.get());
    }
}

class! {
    pub WorldSingleEvent2(WorldSingleEvent2Fields): SingleEvent, "com.openrsc.server.model.world.World$2" [] {
        outer: World,
        c_loc: GameObjectLoc,
        c_force_full_block: bool,
    }
    methods {
        SINGLE_EVENT_ACTION: fn(&Obj) = |this| WorldSingleEvent2::of(this).action();
    }
}

impl WorldSingleEvent2 {
    pub fn new(outer: &World, c_loc: &GameObjectLoc, c_force_full_block: bool, world: &World, owner: &Player, delay: i32, descriptor: &Str) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.f().c_loc.set(c_loc.clone());
        this.f().c_force_full_block.set(c_force_full_block);
        this.init(world, owner, delay, descriptor);
        this
    }
    pub fn init(&self, world: &World, owner: &Player, delay: i32, descriptor: &Str) {
        SingleEvent::init(self, world, owner, delay, descriptor);
    }
    pub fn action(&self) {
        self.f().outer.get().register_game_object(&GameObject::new(&self.get_world(), &self.f().c_loc.get()));
        if self.f().c_force_full_block.get() {
            self.f().outer.get().get_tile_2(self.f().c_loc.get().get_x(), self.f().c_loc.get().get_y()).f().traversal_mask.set(((self.f().outer.get().get_tile_2(self.f().c_loc.get().get_x(), self.f().c_loc.get().get_y()).f().traversal_mask.get() as i32) | (64)) as i8);
        }
    }
}

class! {
    pub WorldSingleEvent3(WorldSingleEvent3Fields): SingleEvent, "com.openrsc.server.model.world.World$3" [] {
        outer: World,
        c_i: GroundItem,
    }
    methods {
        SINGLE_EVENT_ACTION: fn(&Obj) = |this| WorldSingleEvent3::of(this).action();
    }
}

impl WorldSingleEvent3 {
    pub fn new(outer: &World, c_i: &GroundItem, world: &World, owner: &Player, delay: i32, descriptor: &Str) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.f().c_i.set(c_i.clone());
        this.init(world, owner, delay, descriptor);
        this
    }
    pub fn init(&self, world: &World, owner: &Player, delay: i32, descriptor: &Str) {
        SingleEvent::init(self, world, owner, delay, descriptor);
    }
    pub fn action(&self) {
        self.f().outer.get().unregister_item(&self.f().c_i.get());
    }
}

class! {
    pub WorldDelayedEvent1(WorldDelayedEvent1Fields): DelayedEvent, "com.openrsc.server.model.world.World$4" [] {
        outer: World,
        c_player: Player,
    }
    methods {
        GAME_TICK_EVENT_RUN: fn(&Obj) = |this| WorldDelayedEvent1::of(this).run();
    }
}

impl WorldDelayedEvent1 {
    pub fn new(outer: &World, c_player: &Player, world: &World, owner: &Player, delay_ms: i64, descriptor: &Str) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.f().c_player.set(c_player.clone());
        this.init(world, owner, delay_ms, descriptor);
        this
    }
    pub fn init(&self, world: &World, owner: &Player, delay_ms: i64, descriptor: &Str) {
        DelayedEvent::init(self, world, owner, delay_ms, descriptor);
    }
    pub fn run(&self) {
        let result1: Result<Flow<()>, Throwable> = attempt(|| {
        let result2: Result<Flow<()>, Throwable> = attempt(|| {
            let player_channel: Channel = self.f().c_player.get().get_channel();
            if !player_channel.is_null() {
                if player_channel.has_attr(&World::attachment().get()) {
                    player_channel.attr(&World::attachment().get()).set(&null::<ConnectionAttachment>());
                }
                self.f().c_player.get().close();
                self.f().outer.get().get_server().get_packet_filter().remove_player_conn_packet(&player_channel);
            }
            Flow::Next
        });
        match result2 {
            Ok(Flow::Next) => {}
            Ok(_) => unreachable!(),
            Err(thrown) => {
                {
                    let e = thrown;
                }
            }
        }
            Flow::Next
        });
        self.f().c_player.get().unset_channel();
        self.stop();
        match result1 {
            Ok(Flow::Next) => {}
            Ok(_) => unreachable!(),
            Err(thrown) => throw(thrown),
        }
    }
}
