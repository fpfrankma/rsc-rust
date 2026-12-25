// Translated from com.openrsc.server.model.entity.Mob by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Mob(MobFields): Entity, "com.openrsc.server.model.entity.Mob" [] {
        last_movement_time: i64,
        skills: ModelSkills,
        walking_queue: WalkingQueue,
        kill_type: KillType,
        killed: bool,
        poison_damage: i32,
        range_event_npc: RangeEventNpc,
        teleporting: bool,
        unregistering: bool,
        combat_event: CombatEvent,
        has_moved: bool,
        last_movement: i64,
        mob_sprite: i32,
        stat_restoration_event: StatRestorationEvent,
        warned_to_move: bool,
        uuid: Uuid,
        combat_timer: i64,
        ran_away_timer: i64,
        combat_with: Mob,
        last_combat_with: Mob,
        follow_event: GameTickEvent,
        following: Mob,
        possession_event: GameTickEvent,
        lain_event: GameTickEvent,
        possessing: Mob,
        possessing_username: Str,
        knows_possessee_logged_out: bool,
        related_mob: Mob,
        hits_made: i32,
        last_combat_state: CombatState,
        sprite_changed: bool,
        update_flags: UpdateFlags,
        busy: Shared<bool>,
        view_area: ViewArea,
        npc_interaction: NpcInteraction,
        end_follow_radius: i32,
        drop_item_event: Item,
        drop_item_index: i32,
        talk_to_npc_event: Player,
    }
    methods {
        ENTITY_IS_ON: fn(&Obj, i32, i32) -> bool = |this, x, y| Mob::of(this).is_on(x, y);
        ENTITY_SET_LOCATION: fn(&Obj, &Point) = |this, point| Mob::of(this).set_location(point);
        EQUALS: fn(&Obj, &Object) -> bool = |this, obj| Mob::of(this).mob_equals(obj);
    }
}

impl Mob {
    pub const DEFAULT_PROJECTILE_RADIUS: i32 = 5;
    pub fn init(&self, world: &World, type_: EntityEntityType) {
        Entity::init(self, world, type_);
        self.f().last_movement_time.set(0);
        self.f().skills.set(ModelSkills::new(&self.get_world(), self));
        self.f().walking_queue.set(WalkingQueue::new(self));
        self.f().kill_type.set(KillType::COMBAT);
        self.f().killed.set(false);
        self.f().poison_damage.set(0);
        self.f().last_movement.set(System::current_time_millis());
        self.f().mob_sprite.set(0);
        self.f().warned_to_move.set(false);
        self.f().combat_timer.set(0);
        self.f().ran_away_timer.set(0);
        self.f().combat_with.set(null());
        self.f().last_combat_with.set(null());
        self.f().possession_event.set(null());
        self.f().lain_event.set(null());
        self.f().knows_possessee_logged_out.set(false);
        self.f().hits_made.set(0);
        self.f().last_combat_state.set(CombatState::WAITING);
        self.f().sprite_changed.set(false);
        self.f().update_flags.set(UpdateFlags::new());
        self.f().busy.set(Shared::<bool>::new_boolean(false));
        self.f().view_area.set(ViewArea::new(self));
        self.f().npc_interaction.set(null());
        self.f().end_follow_radius.set(-1);
        self.f().drop_item_event.set(null());
        self.f().drop_item_index.set(-1);
        self.f().talk_to_npc_event.set(null());
        self.f().stat_restoration_event.set(StatRestorationEvent::new(&self.get_world(), self));
        self.f().uuid.set(Uuid::random_uuid());
    }
    pub fn get_weapon_aim_points(&self) -> i32 {
        match self.find::<fn(&Obj) -> i32>(MOB_GET_WEAPON_AIM_POINTS) {
            Some(found) => found(self.obj_ref()),
            None => missing("model.entity.Mob.getWeaponAimPoints()"),
        }
    }
    pub fn get_weapon_power_points(&self) -> i32 {
        match self.find::<fn(&Obj) -> i32>(MOB_GET_WEAPON_POWER_POINTS) {
            Some(found) => found(self.obj_ref()),
            None => missing("model.entity.Mob.getWeaponPowerPoints()"),
        }
    }
    pub fn get_armour_points(&self) -> i32 {
        match self.find::<fn(&Obj) -> i32>(MOB_GET_ARMOUR_POINTS) {
            Some(found) => found(self.obj_ref()),
            None => missing("model.entity.Mob.getArmourPoints()"),
        }
    }
    pub fn get_combat_style(&self) -> i32 {
        match self.find::<fn(&Obj) -> i32>(MOB_GET_COMBAT_STYLE) {
            Some(found) => found(self.obj_ref()),
            None => missing("model.entity.Mob.getCombatStyle()"),
        }
    }
    pub fn state_is_invisible(&self) -> bool {
        match self.find::<fn(&Obj) -> bool>(MOB_STATE_IS_INVISIBLE) {
            Some(found) => found(self.obj_ref()),
            None => missing("model.entity.Mob.stateIsInvisible()"),
        }
    }
    pub fn state_is_invulnerable(&self) -> bool {
        match self.find::<fn(&Obj) -> bool>(MOB_STATE_IS_INVULNERABLE) {
            Some(found) => found(self.obj_ref()),
            None => missing("model.entity.Mob.stateIsInvulnerable()"),
        }
    }
    pub fn is_on(&self, x: i32, y: i32) -> bool {
        return x == self.get_x() && y == self.get_y();
    }
    pub fn at_object(&self, o: &GameObject) -> bool {
        let boundaries: Array<Point> = o.get_object_boundary();
        let low: Point = boundaries.at(0);
        let high: Point = boundaries.at(1);
        if o.get_type() == 0 {
            if o.get_game_object_def().get_type() == 2 || o.get_game_object_def().get_type() == 3 {
                return self.get_x() >= low.get_x() && self.get_x() <= high.get_x() && self.get_y() >= low.get_y() && self.get_y() <= high.get_y();
            } else {
                return self.can_reach_4(low.get_x(), high.get_x(), low.get_y(), high.get_y()) || self.finished_path() && self.can_reach_diagonal(low.get_x(), high.get_x(), low.get_y(), high.get_y()) || self.close_spec_object(o);
            }
        } else if o.get_type() == 1 {
            return self.get_x() >= low.get_x() && self.get_x() <= high.get_x() && self.get_y() >= low.get_y() && self.get_y() <= high.get_y();
        }
        return false;
    }
    pub fn close_spec_object(&self, o: &GameObject) -> bool {
        let boundaries: Array<Point> = o.get_object_boundary();
        let low: Point = boundaries.at(0);
        let high: Point = boundaries.at(1);
        let low_x_diff: i32 = i32::abs(self.get_x() - low.get_x());
        let high_x_diff: i32 = i32::abs(self.get_x() - high.get_x());
        let low_y_diff: i32 = i32::abs(self.get_y() - low.get_y());
        let high_y_diff: i32 = i32::abs(self.get_y() - high.get_y());
        if o.get_id() >= 1190 && o.get_id() <= 1225 {
            if (low_x_diff <= 2 || high_x_diff <= 2) && (low_y_diff <= 2 || high_y_diff <= 2) {
                return true;
            }
        } else if o.get_id() == 1227 {
            if (low_x_diff <= 2 || high_x_diff <= 2) && high_y_diff <= 3 {
                return true;
            } else if o.get_id() >= 1228 && o.get_id() <= 1232 {
                if (low_x_diff <= 2 || high_x_diff <= 2) && (low_y_diff <= 2 || high_y_diff <= 2) {
                    return true;
                }
            }
        }
        return false;
    }
    pub fn can_reach_4(&self, min_x: i32, max_x: i32, min_y: i32, max_y: i32) -> bool {
        if self.get_x() >= min_x && self.get_x() <= max_x && self.get_y() >= min_y && self.get_y() <= max_y {
            return true;
        }
        if min_x <= self.get_x() - 1 && max_x >= self.get_x() - 1 && min_y <= self.get_y() && max_y >= self.get_y() && (self.get_world().get_tile_2(self.get_x() - 1, self.get_y()).f().traversal_mask.get() as i32) & CollisionFlag::WALL_WEST == 0 {
            return true;
        }
        if 1 + self.get_x() >= min_x && self.get_x() + 1 <= max_x && self.get_y() >= min_y && max_y >= self.get_y() && CollisionFlag::WALL_EAST & (self.get_world().get_tile_2(self.get_x() + 1, self.get_y()).f().traversal_mask.get() as i32) == 0 {
            return true;
        }
        if min_x <= self.get_x() && max_x >= self.get_x() && self.get_y() - 1 >= min_y && max_y >= self.get_y() - 1 && CollisionFlag::WALL_SOUTH & (self.get_world().get_tile_2(self.get_x(), self.get_y() - 1).f().traversal_mask.get() as i32) == 0 {
            return true;
        }
        return false;
    }
    pub fn can_reach_diagonal(&self, min_x: i32, max_x: i32, min_y: i32, max_y: i32) -> bool {
        if min_x <= self.get_x() && self.get_x() <= max_x && min_y <= self.get_y() + 1 && max_y >= self.get_y() + 1 && CollisionFlag::WALL_NORTH & (self.get_world().get_tile_2(self.get_x(), self.get_y() + 1).f().traversal_mask.get() as i32) == 0 {
            return true;
        }
        if min_x <= self.get_x() - 1 && max_x >= self.get_x() - 1 && min_y <= self.get_y() - 1 && max_y >= self.get_y() - 1 && (self.get_world().get_tile_2(self.get_x() - 1, self.get_y() - 1).f().traversal_mask.get() as i32) & CollisionFlag::WALL_SOUTH_WEST == 0 {
            return true;
        }
        if 1 + self.get_x() >= min_x && self.get_x() + 1 <= max_x && self.get_y() - 1 >= min_y && max_y >= self.get_y() - 1 && CollisionFlag::WALL_SOUTH_EAST & (self.get_world().get_tile_2(self.get_x() + 1, self.get_y() - 1).f().traversal_mask.get() as i32) == 0 {
            return true;
        }
        if min_x <= self.get_x() - 1 && max_x >= self.get_x() - 1 && min_y <= self.get_y() + 1 && max_y >= self.get_y() + 1 && (self.get_world().get_tile_2(self.get_x() - 1, self.get_y() + 1).f().traversal_mask.get() as i32) & CollisionFlag::WALL_NORTH_WEST == 0 {
            return true;
        }
        if 1 + self.get_x() >= min_x && self.get_x() + 1 <= max_x && self.get_y() + 1 >= min_y && max_y >= self.get_y() + 1 && CollisionFlag::WALL_NORTH_EAST & (self.get_world().get_tile_2(self.get_x() + 1, self.get_y() + 1).f().traversal_mask.get() as i32) == 0 {
            return true;
        }
        return false;
    }
    pub fn can_reach(&self, e: &Entity) -> bool {
        let mut current_coords: Array<i32> = arr!([self.get_x(), self.get_y()]);
        while current_coords.at(0) != e.get_x() || current_coords.at(1) != e.get_y() {
            current_coords = self.next_step(current_coords.at(0), current_coords.at(1), e);
            if current_coords.is_null() {
                return false;
            }
        }
        return true;
    }
    pub fn next_step(&self, my_x: i32, my_y: i32, e: &Entity) -> Array<i32> {
        if my_x == e.get_x() && my_y == e.get_y() {
            return arr!([my_x, my_y]);
        }
        let mut new_x: i32 = my_x;
        let mut new_y: i32 = my_y;
        let mut my_x_blocked: bool = false;
        let mut my_y_blocked: bool = false;
        let mut new_x_blocked: bool = false;
        let mut new_y_blocked: bool = false;
        if my_x > e.get_x() {
            my_x_blocked = self.is_blocking_4(e, my_x - 1, my_y, 8);
            new_x = my_x - 1;
        } else if my_x < e.get_x() {
            my_x_blocked = self.is_blocking_4(e, my_x + 1, my_y, 2);
            new_x = my_x + 1;
        }
        if my_y > e.get_y() {
            my_y_blocked = self.is_blocking_4(e, my_x, my_y - 1, 4);
            new_y = my_y - 1;
        } else if my_y < e.get_y() {
            my_y_blocked = self.is_blocking_4(e, my_x, my_y + 1, 1);
            new_y = my_y + 1;
        }
        if my_x_blocked && my_y_blocked || my_x_blocked && my_y == new_y || my_y_blocked && my_x == new_x {
            return null();
        }
        if new_x > my_x {
            new_x_blocked = self.is_blocking_4(e, new_x, new_y, 2);
        } else if new_x < my_x {
            new_x_blocked = self.is_blocking_4(e, new_x, new_y, 8);
        }
        if new_y > my_y {
            new_y_blocked = self.is_blocking_4(e, new_x, new_y, 1);
        } else if new_y < my_y {
            new_y_blocked = self.is_blocking_4(e, new_x, new_y, 4);
        }
        if new_x_blocked && new_y_blocked || new_x_blocked && my_y == new_y || my_y_blocked && my_x == new_x {
            return null();
        }
        if my_x_blocked && new_x_blocked || my_y_blocked && new_y_blocked {
            return null();
        }
        return arr!([new_x, new_y]);
    }
    pub fn is_blocking_4(&self, e: &Entity, x: i32, y: i32, bit: i32) -> bool {
        let val: i32 = self.get_world().get_tile_2(x, y).f().traversal_mask.get() as i32;
        if val & bit != 0 {
            return true;
        }
        if val & 16 != 0 {
            return true;
        }
        if val & 32 != 0 {
            return true;
        }
        return val & 64 != 0 && (e.is::<Npc>() || e.is::<Player>() || e.is::<GroundItem>() && !e.cast::<GroundItem>().is_on(x, y) || e.is::<GameObject>() && !e.cast::<GameObject>().is_on(x, y));
    }
    pub fn within_range(&self, e: &Entity) -> bool {
        if !e.is_null() {
            return self.get_location().within_range(&e.get_location(), 2 * 8 - 1);
        }
        return false;
    }
    pub fn within_authentic_range_additionally(&self, player_to_update: &Player) -> bool {
        if !player_to_update.is_null() {
            return true;
        }
        return false;
    }
    pub fn within_grid_range(&self, e: &Entity) -> bool {
        if !e.is_null() {
            return self.get_location().within_grid_range(&e.get_location(), 2);
        }
        return false;
    }
    pub fn within4_grid_range(&self, e: &Entity) -> bool {
        if !e.is_null() {
            return self.get_location().within_grid_range(&e.get_location(), 4);
        }
        return false;
    }
    pub fn face(&self, entity: &Entity) {
        if !entity.is_null() && !entity.get_location().is_null() {
            let dir: i32 = Formulae::get_direction(self, entity.get_x(), entity.get_y());
            if dir != -1 {
                self.set_sprite(dir);
            }
        }
    }
    pub fn face_2(&self, x: i32, y: i32) {
        let dir: i32 = Formulae::get_direction(self, x, y);
        if dir != -1 {
            self.set_sprite(dir);
        }
    }
    pub fn face_point(&self, location: &Point) {
        let dir: i32 = Formulae::get_direction(self, location.get_x(), location.get_y());
        if dir != -1 {
            self.set_sprite(dir);
        }
    }
    pub fn set_following_2(&self, mob: &Mob, radius: i32) {
        self.set_following_4(mob, radius, true, false);
    }
    pub fn set_following_3(&self, mob: &Mob, radius: i32, can_interrupt: bool) {
        self.set_following_4(mob, radius, can_interrupt, false);
    }
    pub fn set_following_4(&self, mob: &Mob, radius: i32, can_interrupt: bool, stop_at_end: bool) {
        if self.is_following() {
            self.reset_following();
        }
        if stop_at_end {
            self.set_end_follow_radius(radius);
        }
        self.f().following.set(mob.clone());
        self.f().follow_event.set(MobGameTickEvent1::new(self, mob, can_interrupt, radius, &self.get_world(), self, 0, &s("Mob Following Mob"), DuplicationStrategy::ONE_PER_MOB).up());
        self.get_world().get_server().get_game_event_handler().add(&self.f().follow_event.get());
    }
    pub fn set_possessing(&self, mob: &Mob) {
        self.f().possessing.set(mob.clone());
        if mob.is::<Player>() {
            self.f().possessing_username.set(mob.cast::<Player>().get_username());
        } else {
            self.f().possessing_username.set(self.f().possessing.get().cast::<Npc>().get_def().get_name());
        }
        self.f().possession_event.set(MobGameTickEvent2::new(self, &self.get_world(), self, 0, &s("Moderator possessing Mob"), DuplicationStrategy::ALLOW_MULTIPLE).up());
        self.get_world().get_server().get_game_event_handler().add(&self.f().possession_event.get());
    }
    pub fn reset_following_1(&self, tell_left: bool) {
        self.f().following.set(null());
        self.set_end_follow_radius(-1);
        if !self.f().follow_event.get().is_null() {
            self.f().follow_event.get().stop();
            let geh: GameEventHandler = self.get_world().get_server().get_game_event_handler();
            if geh.has(&self.f().follow_event.get()) {
                geh.remove(&self.f().follow_event.get());
            }
            self.f().follow_event.set(null());
        }
        if !self.f().lain_event.get().is_null() {
            self.f().lain_event.get().stop();
            self.f().lain_event.set(null());
        }
        if !self.f().possession_event.get().is_null() {
            if tell_left {
                if self.is::<Player>() {
                    if self.f().possessing.get().is::<Player>() {
                        self.cast::<Player>().message(&cat!("Your spirit has left @mag@", self.f().possessing_username.get(), "@whi@ and returned to your body."));
                    } else {
                        self.cast::<Player>().message(&cat!("Your spirit has left @mag@", self.f().possessing.get().cast::<Npc>().get_def().get_name(), "@whi@ and returned to your body."));
                        self.cast::<Player>().set_cache_invisible(false);
                    }
                }
            }
            self.f().possession_event.get().stop();
            self.f().possession_event.set(null());
            self.f().possessing.set(null());
            self.f().possessing_username.set(null());
        }
        self.reset_path();
    }
    pub fn reset_following(&self) {
        self.reset_following_1(true);
    }
    pub fn set_location_2(&self, point: &Point, teleported: bool) {
        match self.find::<fn(&Obj, &Point, bool)>(MOB_SET_LOCATION_2) {
            Some(found) => found(self.obj_ref(), point, teleported),
            None => self.mob_set_location_2(point, teleported),
        }
    }
    pub fn mob_set_location_2(&self, point: &Point, teleported: bool) {
        if !teleported && self.get_location().is_within1_tile(point) {
            self.set_has_moved(true);
        } else {
            self.set_teleporting(true);
        }
        self.set_last_moved();
        self.set_warned_to_move(false);
        Entity::entity_set_location(self, point);
    }
    pub fn update_position(&self) {
        match self.find::<fn(&Obj)>(MOB_UPDATE_POSITION) {
            Some(found) => found(self.obj_ref()),
            None => self.mob_update_position(),
        }
    }
    pub fn mob_update_position(&self) {
        let now: i64 = System::current_time_millis();
        let do_walk: bool = true;
        if do_walk {
            self.get_walking_queue().process_next_movement();
            self.f().last_movement_time.set(now);
        }
    }
    pub fn walk(&self, x: i32, y: i32) {
        self.get_walking_queue().reset();
        let path: Path = Path::new(self, PathPathType::WALK_TO_POINT);
        {
            path.add_step(x, y);
            path.finish();
        }
        self.get_walking_queue().set_path(&path);
    }
    pub fn walk_to_entity_a_star(&self, x: i32, y: i32) {
        self.walk_to_entity_a_star_3(x, y, 20);
    }
    pub fn walk_to_entity_a_star_3(&self, x: i32, y: i32, depth: i32) {
        self.get_walking_queue().reset();
        let mob_pos: Point = Point::new(self.get_x(), self.get_y());
        let path_finder: AStarPathfinder = AStarPathfinder::new(&self.get_world(), &mob_pos, &Point::new(x, y), depth);
        path_finder.feed_path(&Path::new(self, PathPathType::WALK_TO_ENTITY));
        let new_path: Path = path_finder.find_path();
        if new_path.is_null() {
            self.walk_to_entity(x, y);
        } else {
            self.get_walking_queue().set_path(&new_path);
        }
    }
    pub fn walk_to_entity(&self, x: i32, y: i32) {
        self.get_walking_queue().reset();
        let path: Path = Path::new(self, PathPathType::WALK_TO_ENTITY);
        path.add_step(x, y);
        path.finish();
        self.get_walking_queue().set_path(&path);
    }
    pub fn start_combat(&self, victim: &Mob) {
        let lock: Mob = if self.get_uuid().compare_to(victim.get_uuid()) > 0 { self.clone() } else { victim.clone() };
        {
            if self.in_combat() || victim.in_combat() {
                return;
            }
            let mut got_under_attack: bool = false;
            if self.is_player() {
                self.cast::<Player>().reset_all();
                self.cast::<Player>().produce_under_attack();
            } else if self.is_npc() {
                self.cast::<Npc>().produce_under_attack();
            } else {
                if !self.is_npc() {
                    victim.cast::<Player>().produce_under_attack();
                } else {
                    victim.cast::<Npc>().produce_under_attack();
                }
            }
            self.reset_path();
            self.reset_range();
            victim.reset_path();
            victim.reset_range();
            let mut victim_sprite: i32 = 8;
            let mut our_sprite: i32 = 9;
            if self.is_npc() && victim.is_player() || self.is_npc() && victim.is_npc() {
                victim_sprite = 9;
                our_sprite = 8;
            }
            victim.set_sprite(victim_sprite);
            victim.set_opponent(self);
            victim.set_combat_timer();
            if victim.is_player() {
                let player_victim: Player = victim.cast::<Player>();
                if self.is_player() {
                    self.cast::<Player>().set_skulled_on(&player_victim);
                }
                player_victim.reset_all();
                got_under_attack = true;
                player_victim.release_under_attack();
                if player_victim.is_sleeping() {
                    ActionSender::send_wake_up(&player_victim, false, false);
                    ActionSender::send_fatigue(&player_victim);
                }
            } else {
                if self.is_npc() {
                    let attacker: Npc = self.cast::<Npc>();
                    attacker.release_under_attack();
                } else {
                    let attacker: Player = self.cast::<Player>();
                    attacker.release_under_attack();
                }
            }
            if victim.is_npc() {
                let npc_victim: Npc = victim.cast::<Npc>();
                got_under_attack = true;
                npc_victim.release_under_attack();
            } else {
                if self.is_npc() {
                    let attacker: Npc = self.cast::<Npc>();
                    attacker.release_under_attack();
                } else {
                    let attacker: Player = self.cast::<Player>();
                    attacker.release_under_attack();
                }
            }
            self.set_location_2(&victim.get_location(), false);
            self.set_sprite(our_sprite);
            self.set_opponent(victim);
            self.set_combat_timer();
            let interaction: NpcInteraction = NpcInteraction::NPC_ATTACK;
            if victim.is_player() && self.is_npc() {
                NpcInteraction::set_interactions(&self.cast::<Npc>(), &victim.cast::<Player>(), interaction);
            }
            self.f().combat_event.set(CombatEvent::new(&self.get_world(), self, victim));
            victim.set_combat_event(&self.f().combat_event.get());
            self.get_world().get_server().get_game_event_handler().add(&self.f().combat_event.get());
            if got_under_attack {
                if victim.is_player() {
                    victim.cast::<Player>().message(&s("You are under attack!"));
                    ActionSender::send_sound(&victim.cast::<Player>(), &s("underattack"));
                }
            }
        }
    }
    pub fn reset_combat_event(&self) {
        match self.find::<fn(&Obj)>(MOB_RESET_COMBAT_EVENT) {
            Some(found) => found(self.obj_ref()),
            None => self.mob_reset_combat_event(),
        }
    }
    pub fn mob_reset_combat_event(&self) {
        if !self.f().combat_event.get().is_null() {
            self.f().combat_event.get().reset_combat();
        }
    }
    pub fn reset_range(&self) {
        match self.find::<fn(&Obj)>(MOB_RESET_RANGE) {
            Some(found) => found(self.obj_ref()),
            None => self.mob_reset_range(),
        }
    }
    pub fn mob_reset_range(&self) {
        if !self.f().range_event_npc.get().is_null() {
            self.f().range_event_npc.get().stop();
            self.f().range_event_npc.set(null());
        }
    }
    pub fn cure(&self) {
        let me: Mob = self.clone();
        let poison_event: PoisonEvent = self.get_attribute_2(&s("poisonEvent"), &null::<PoisonEvent>());
        if !poison_event.is_null() {
            poison_event.stop();
            self.remove_attribute(&s("poisonEvent"));
            if me.is_player() {
                if me.cast::<Player>().get_cache().has_key(&s("poisoned")) {
                    me.cast::<Player>().get_cache().remove(&s("poisoned"));
                }
            }
        }
    }
    pub fn damage(&self, damage: i32) {
        let new_hp: i32 = self.f().skills.get().get_level(Skill::HITS().get().id().unwrap()) - damage;
        if new_hp <= 0 {
            if self.is_player() {
                self.killed_by(&self.f().combat_with.get());
            } else {
                self.killed_by(&self.f().combat_with.get());
            }
        } else {
            self.f().skills.get().set_level(Skill::HITS().get().id().unwrap(), new_hp);
        }
        if self.is_player() {
            let player: Player = self.cast::<Player>();
            ActionSender::send_stat(&player, Skill::HITS().get().id().unwrap());
        }
        self.get_update_flags().set_damage(&Damage::new(self, damage));
    }
    pub fn start_poison_event(&self) {
        if !self.get_attribute_2(&s("poisonEvent"), &null::<Object>()).is_null() {
            self.cure();
        }
        let poison_event: PoisonEvent = PoisonEvent::new(&self.get_world(), self, self.get_poison_damage());
        self.set_attribute(&s("poisonEvent"), &poison_event.obj());
        self.get_world().get_server().get_game_event_handler().add(&poison_event);
    }
    pub fn reset_after_update(&self) {
        self.set_has_moved(false);
        self.reset_sprite_changed();
        self.get_update_flags().reset();
        self.set_teleporting(false);
    }
    pub fn get_level(&self, skill_id: i32) -> i32 {
        return self.f().skills.get().get_level(skill_id);
    }
    pub fn finished_path(&self) -> bool {
        return self.get_walking_queue().finished();
    }
    pub fn get_uuid(&self) -> Uuid {
        match self.find::<fn(&Obj) -> Uuid>(MOB_GET_UUID) {
            Some(found) => found(self.obj_ref()),
            None => self.mob_get_uuid(),
        }
    }
    pub fn mob_get_uuid(&self) -> Uuid {
        return self.f().uuid.get();
    }
    pub fn get_combat_event(&self) -> CombatEvent {
        return self.f().combat_event.get();
    }
    pub fn set_combat_event(&self, combat_event2: &CombatEvent) {
        self.f().combat_event.set(combat_event2.clone());
    }
    pub fn get_combat_state(&self) -> CombatState {
        return self.f().last_combat_state.get();
    }
    pub fn get_combat_timer(&self) -> i64 {
        return self.f().combat_timer.get();
    }
    pub fn set_combat_timer_1(&self, delay: i32) {
        self.f().combat_timer.set(System::current_time_millis() + (delay as i64));
    }
    pub fn set_combat_timer(&self) {
        self.f().combat_timer.set(System::current_time_millis());
    }
    pub fn get_follow_event(&self) -> GameTickEvent {
        return self.f().follow_event.get();
    }
    pub fn get_following(&self) -> Mob {
        return self.f().following.get();
    }
    pub fn get_possessing(&self) -> Mob {
        return self.f().possessing.get();
    }
    pub fn get_hits_made(&self) -> i32 {
        return self.f().hits_made.get();
    }
    pub fn set_hits_made(&self, i: i32) {
        self.f().hits_made.set(i);
    }
    pub fn get_last_moved(&self) -> i64 {
        return self.f().last_movement.get();
    }
    pub fn get_opponent(&self) -> Mob {
        return self.f().combat_with.get();
    }
    pub fn set_opponent(&self, opponent: &Mob) {
        self.f().combat_with.set(opponent.clone());
    }
    pub fn get_last_opponent(&self) -> Mob {
        return self.f().last_combat_with.get();
    }
    pub fn set_last_opponent(&self, opponent: &Mob) {
        self.f().last_combat_with.set(opponent.clone());
    }
    pub fn get_sprite(&self) -> i32 {
        return self.f().mob_sprite.get();
    }
    pub fn set_sprite(&self, x: i32) {
        if self.f().mob_sprite.get() != x {
            self.set_sprite_changed();
            self.f().mob_sprite.set(x);
        }
    }
    pub fn get_stat_restoration_event(&self) -> StatRestorationEvent {
        return self.f().stat_restoration_event.get();
    }
    pub fn try_resync_stat_event(&self) {
        self.f().stat_restoration_event.get().try_resync_stat();
    }
    pub fn try_resync_hit_event(&self) {
        self.f().stat_restoration_event.get().try_resync_hit();
    }
    pub fn get_update_flags(&self) -> UpdateFlags {
        return self.f().update_flags.get();
    }
    pub fn get_view_area(&self) -> ViewArea {
        return self.f().view_area.get();
    }
    pub fn get_walking_queue(&self) -> WalkingQueue {
        return self.f().walking_queue.get();
    }
    pub fn has_moved(&self) -> bool {
        return self.f().has_moved.get();
    }
    pub fn get_ran_away_timer(&self) -> i64 {
        return self.f().ran_away_timer.get();
    }
    pub fn inc_hits_made(&self) {
        self.f().hits_made.add(1);
    }
    pub fn in_combat(&self) -> bool {
        return (self.f().mob_sprite.get() == 8 || self.f().mob_sprite.get() == 9) && !self.f().combat_with.get().is_null();
    }
    pub fn is_busy(&self) -> bool {
        return self.f().busy.get().get();
    }
    pub fn set_busy(&self, busy: bool) {
        self.f().busy.get().set(busy);
    }
    pub fn is_following(&self) -> bool {
        return !self.f().follow_event.get().is_null() && !self.f().following.get().is_null();
    }
    pub fn set_following(&self, mob: &Mob) {
        self.set_following_2(mob, 1);
    }
    pub fn killed_by(&self, mob: &Mob) {
        match self.find::<fn(&Obj, &Mob)>(MOB_KILLED_BY) {
            Some(found) => found(self.obj_ref(), mob),
            None => missing("model.entity.Mob.killedBy(com.openrsc.server.model.entity.Mob)"),
        }
    }
    pub fn reset_path(&self) {
        self.get_walking_queue().reset();
    }
    pub fn reset_sprite_changed(&self) {
        self.f().sprite_changed.set(false);
    }
    pub fn set_last_combat_state(&self, last_combat_state: CombatState) {
        self.f().last_combat_state.set(last_combat_state);
    }
    pub fn set_last_moved(&self) {
        self.f().last_movement.set(System::current_time_millis());
    }
    pub fn set_has_moved(&self, moved: bool) {
        self.f().has_moved.set(moved);
    }
    pub fn set_ran_away_timer(&self) {
        self.f().ran_away_timer.set(self.get_world().get_server().get_current_tick());
    }
    pub fn reset_ran_away_timer(&self) {
        self.f().ran_away_timer.set(0);
    }
    pub fn set_location(&self, point: &Point) {
        self.set_location_2(point, false);
    }
    pub fn set_warned_to_move(&self, moved: bool) {
        self.f().warned_to_move.set(moved);
    }
    pub fn set_sprite_changed(&self) {
        self.f().sprite_changed.set(true);
    }
    pub fn sprite_changed(&self) -> bool {
        return self.f().sprite_changed.get();
    }
    pub fn warned_to_move(&self) -> bool {
        return self.f().warned_to_move.get();
    }
    pub fn get_skills(&self) -> ModelSkills {
        return self.f().skills.get();
    }
    pub fn get_combat_level_1(&self, is_special: bool) -> i32 {
        return self.get_skills().get_combat_level(self, is_special);
    }
    pub fn get_combat_level(&self) -> i32 {
        return self.get_skills().get_combat_level(self, false);
    }
    pub fn is_teleporting(&self) -> bool {
        return self.f().teleporting.get();
    }
    pub fn set_teleporting(&self, teleporting: bool) {
        self.f().teleporting.set(teleporting);
    }
    pub fn is_unregistering(&self) -> bool {
        return self.f().unregistering.get();
    }
    pub fn set_unregistering(&self, unregistering: bool) {
        self.f().unregistering.set(unregistering);
    }
    pub fn get_kill_type(&self) -> KillType {
        return self.f().kill_type.get();
    }
    pub fn set_kill_type(&self, kill_type: KillType) {
        self.f().kill_type.set(kill_type);
    }
    pub fn get_poison_damage(&self) -> i32 {
        return self.f().poison_damage.get();
    }
    pub fn set_poison_damage(&self, poison_damage: i32) {
        self.f().poison_damage.set(poison_damage);
    }
    pub fn set_drop_item_event(&self, index: i32, item: &Item) {
        self.f().drop_item_index.set(index);
        self.f().drop_item_event.set(item.clone());
    }
    pub fn get_drop_item_event(&self) -> Item {
        return self.f().drop_item_event.get();
    }
    pub fn run_drop_event(&self, from_inventory: bool) {
        if !self.is_player() {
            return;
        }
        let player: Player = self.cast::<Player>();
        let item: Item = player.get_drop_item_event();
        let index: i32 = self.f().drop_item_index.get();
        self.set_drop_item_event(-1, &null());
        if item.is_null() {
            return;
        }
        self.get_world().get_server().get_plugin_handler().up::<IPluginHandler>().handle_plugin_3(DropObjTrigger::CLASS, &player, &arr!([player.obj(), index.obj(), item.obj(), from_inventory.obj()]));
    }
    pub fn set_talk_to_npc_event(&self, player: &Player) {
        self.f().talk_to_npc_event.set(player.clone());
    }
    pub fn get_talk_to_npc_event(&self) -> Player {
        return self.f().talk_to_npc_event.get();
    }
    pub fn run_talk_to_npc_event(&self) {
        let player: Player = self.get_talk_to_npc_event();
        self.set_talk_to_npc_event(&null());
        player.get_world().get_server().get_plugin_handler().up::<IPluginHandler>().handle_plugin_3(TalkNpcTrigger::CLASS, &player, &arr!([player.obj(), self.obj()]));
    }
    pub fn equals(&self, obj: &Object) -> bool {
        match self.find::<fn(&Obj, &Object) -> bool>(MOB_EQUALS) {
            Some(found) => found(self.obj_ref(), obj),
            None => self.mob_equals(obj),
        }
    }
    pub fn mob_equals(&self, obj: &Object) -> bool {
        if obj.is::<Mob>() {
            return obj.cast::<Mob>().get_uuid().equals(&self.f().uuid.get());
        }
        return false;
    }
    pub fn set_npc_interaction(&self, interaction: NpcInteraction) {
        self.f().npc_interaction.set(interaction);
    }
    pub fn get_npc_interaction(&self) -> NpcInteraction {
        return self.f().npc_interaction.get();
    }
    pub fn set_end_follow_radius(&self, end_follow_radius: i32) {
        self.f().end_follow_radius.set(end_follow_radius);
    }
    pub fn get_end_follow_radius(&self) -> i32 {
        return self.f().end_follow_radius.get();
    }
}

class! {
    pub MobGameTickEvent1(MobGameTickEvent1Fields): GameTickEvent, "com.openrsc.server.model.entity.Mob$1" [] {
        outer: Mob,
        c_mob: Mob,
        c_can_interrupt: bool,
        c_radius: i32,
    }
    methods {
        GAME_TICK_EVENT_RUN: fn(&Obj) = |this| MobGameTickEvent1::of(this).run();
    }
}

impl MobGameTickEvent1 {
    pub fn new(outer: &Mob, c_mob: &Mob, c_can_interrupt: bool, c_radius: i32, world: &World, owner: &Mob, ticks: i64, descriptor: &Str, duplication_strategy: DuplicationStrategy) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.f().c_mob.set(c_mob.clone());
        this.f().c_can_interrupt.set(c_can_interrupt);
        this.f().c_radius.set(c_radius);
        this.init(world, owner, ticks, descriptor, duplication_strategy);
        this
    }
    pub fn init(&self, world: &World, owner: &Mob, ticks: i64, descriptor: &Str, duplication_strategy: DuplicationStrategy) {
        GameTickEvent::init(self, world, owner, ticks, descriptor, duplication_strategy);
    }
    pub fn run(&self) {
        if self.get_delay_ticks() == 0 {
            self.set_delay_ticks(1);
        }
        if self.f().c_mob.get().is_removed() || self.f().outer.get().in_combat() {
            self.f().outer.get().reset_following();
            return;
        }
        let duel_active: bool = self.f().outer.get().is_player() && self.f().outer.get().cast::<Player>().get_duel().is_duel_active();
        let should_interrupt: bool = self.f().c_can_interrupt.get() && (!duel_active && self.f().outer.get().is_busy());
        let should_stop_walking: bool = self.f().outer.get().within_range_entity_int(&self.f().c_mob.get(), self.f().c_radius.get()) && PathValidation::check_adjacent_distance_5(&self.get_world(), &self.f().outer.get().get_location(), &self.f().c_mob.get().get_location(), true, false) && self.get_times_ran() >= 1;
        if !self.f().outer.get().within_range(&self.f().c_mob.get()) || should_interrupt {
            if !self.f().c_mob.get().is_following() {
                self.f().outer.get().reset_following();
            }
        } else if self.f().c_radius.get() > 0 && self.f().outer.get().get_walking_queue().get_next_movement().obj().equals(&self.f().c_mob.get().get_location().obj()) || should_stop_walking {
            self.f().outer.get().reset_path();
        } else if self.f().outer.get().finished_path() {
            self.f().outer.get().walk_to_entity(self.f().c_mob.get().get_x(), self.f().c_mob.get().get_y());
        }
    }
}

class! {
    pub MobGameTickEvent2(MobGameTickEvent2Fields): GameTickEvent, "com.openrsc.server.model.entity.Mob$2" [] {
        outer: Mob,
    }
    methods {
        GAME_TICK_EVENT_RUN: fn(&Obj) = |this| MobGameTickEvent2::of(this).run();
    }
}

impl MobGameTickEvent2 {
    pub fn new(outer: &Mob, world: &World, owner: &Mob, ticks: i64, descriptor: &Str, duplication_strategy: DuplicationStrategy) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.init(world, owner, ticks, descriptor, duplication_strategy);
        this
    }
    pub fn init(&self, world: &World, owner: &Mob, ticks: i64, descriptor: &Str, duplication_strategy: DuplicationStrategy) {
        GameTickEvent::init(self, world, owner, ticks, descriptor, duplication_strategy);
    }
    pub fn run(&self) {
        self.set_delay_ticks(1);
        let moderator: Player = self.get_owner().cast::<Player>();
        let possessee: Mob = moderator.get_possessing();
        if possessee.is_null() || possessee.is_removed() {
            if possessee.is::<Player>() {
                if !Mob::f(&moderator).knows_possessee_logged_out.get() {
                    moderator.message(&s("The body you possessed has left this world, but your spirit still searches for them..."));
                    Mob::f(&moderator).knows_possessee_logged_out.set(true);
                }
                let target_player: Player = moderator.get_world().get_player_long(DataConversions::username_to_hash(&Mob::f(&moderator).possessing_username.get()));
                if target_player.is_null() {
                    return;
                }
                moderator.message(&cat!("Your spirit has found @mag@", self.f().outer.get().f().possessing_username.get(), "@whi@ once again."));
                Mob::f(&moderator).knows_possessee_logged_out.set(false);
                self.f().outer.get().set_possessing(&target_player);
            } else {
                if !self.f().outer.get().f().possessing_username.get().is_null() {
                    moderator.message(&cat!("Your spirit leaves the @mag@", self.f().outer.get().f().possessing_username.get(), "@whi@ as it dies..."));
                    moderator.set_cache_invisible(false);
                    self.f().outer.get().reset_following_1(false);
                } else {
                    self.stop();
                }
                return;
            }
        }
        let cur_y: i32 = moderator.get_location().get_y();
        let next_point: Point = possessee.get_walking_queue().get_next_movement();
        moderator.set_location_2(&next_point, false);
        if i32::abs(next_point.get_y() - cur_y) >= 16 {
            ActionSender::send_world_info(&moderator);
        }
    }
}
