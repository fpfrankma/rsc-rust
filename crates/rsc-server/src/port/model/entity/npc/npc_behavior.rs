// Translated from com.openrsc.server.model.entity.npc.NpcBehavior by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub NpcBehavior(NpcBehaviorFields): Obj, "com.openrsc.server.model.entity.npc.NpcBehavior" [] {
        last_movement: i64,
        last_tackle_attempt: i64,
        npc: Npc,
        target: Mob,
        state: NpcBehaviorState,
        aggro_radius: i32,
        draynor_manor_skeleton: bool,
        black_knights_fortress: bool,
        tick_factor: i32,
    }
    methods {
    }
}

impl NpcBehavior {
    #[allow(non_snake_case)]
    pub fn TACKLING_XP() -> &'static Field<Array<i32>> {
        static_field!(Array<i32> = arr!([7, 10, 15, 20]))
    }
    pub fn new(npc: &Npc) -> Self {
        let this = Self::create();
        this.init(npc);
        this
    }
    pub fn init(&self, npc: &Npc) {
        self.f().state.set(NpcBehaviorState::ROAM);
        self.f().npc.set(npc.clone());
        self.f().tick_factor.set(f64::ceil(640.0 / 640.0) as i32);
        self.f().black_knights_fortress.set(npc.get_loc().start_x() > 274 && npc.get_loc().start_x() < 283 && npc.get_loc().start_y() > 432 && npc.get_loc().start_y() < 441);
        self.f().draynor_manor_skeleton.set(npc.get_id() == NpcId::SKELETON_LVL21.id() && npc.get_loc().start_x() >= 208 && npc.get_loc().start_x() <= 211 && npc.get_loc().start_y() >= 545 && npc.get_loc().start_y() <= 546);
        match NpcId::get_by_id(Some(npc.get_id())).checked() {
            NpcId::BANDIT_AGGRESSIVE => {
                self.f().aggro_radius.set(2);
            }
            NpcId::BLACK_KNIGHT => {
                self.f().aggro_radius.set(10);
            }
            NpcId::UNDEADONE => {
                self.f().aggro_radius.set(3);
            }
            _ => {
                self.f().aggro_radius.set(1);
            }
        }
    }
    pub fn tick(&self) {
        if self.f().state.get() == NpcBehaviorState::ROAM {
            self.handle_roam();
        } else if self.f().state.get() == NpcBehaviorState::AGGRO {
            self.handle_aggro();
        } else if self.f().state.get() == NpcBehaviorState::COMBAT {
            self.handle_combat();
        } else if self.f().state.get() == NpcBehaviorState::TACKLE {
            self.handle_tackle();
        } else if self.f().state.get() == NpcBehaviorState::RETREAT || self.f().state.get() == NpcBehaviorState::TACKLE_RETREAT {
            if self.f().npc.get().finished_path() && self.check_combat_timer(self.f().npc.get().get_combat_timer(), 15 * self.f().tick_factor.get()) {
                self.f().npc.get().set_last_combat_state(CombatState::WAITING);
                self.set_roaming();
            }
        }
    }
    pub fn handle_roam(&self) {
        if self.f().npc.get().get_id() == NpcId::FIRST_PLAGUE_SHEEP.id() || self.f().npc.get().get_id() == NpcId::SECOND_PLAGUE_SHEEP.id() || self.f().npc.get().get_id() == NpcId::THIRD_PLAGUE_SHEEP.id() || self.f().npc.get().get_id() == NpcId::FOURTH_PLAGUE_SHEEP.id() {
            return;
        }
        if self.f().npc.get().in_combat() {
            self.f().state.set(NpcBehaviorState::COMBAT);
            self.f().target.set(self.f().npc.get().get_opponent());
            return;
        } else if self.f().npc.get().is_busy() || self.f().npc.get().is_respawning() {
            return;
        }
        if self.check_combat_timer(self.f().npc.get().get_combat_timer(), 5 * self.f().tick_factor.get()) {
            if self.f().npc.get().get_def().is_aggressive() && !self.f().draynor_manor_skeleton.get() || self.f().npc.get().get_location().in_wilderness() || self.f().black_knights_fortress.get() {
                for player in self.f().npc.get().get_view_area().get_players_in_view().each() {
                    if !player.within_range_entity_int(&self.f().npc.get(), self.f().aggro_radius.get()) {
                        continue;
                    }
                    if !self.can_aggro(&player) {
                        continue;
                    }
                    if !self.f().npc.get().get_last_opponent().is_null() && self.f().npc.get().get_last_opponent().obj().equals(&player.obj()) && self.check_combat_timer(self.f().npc.get().get_last_opponent().get_combat_timer(), 15 * self.f().tick_factor.get()) {
                        self.f().npc.get().set_last_opponent(&null());
                        self.set_roaming();
                    } else {
                        self.set_chasing_player(&player);
                        self.handle_aggro();
                        AggroEvent::new(&self.f().npc.get().get_world(), &self.f().npc.get(), &player);
                    }
                    return;
                }
            }
        }
        if System::current_time_millis() - self.f().last_tackle_attempt.get() > ((640 * 5) as i64) && self.check_combat_timer(self.f().npc.get().get_combat_timer(), 5) && self.f().npc.get().get_def().get_name().to_lower_case().equals(&s("gnome baller")) && !(self.f().npc.get().get_id() == NpcId::GNOME_BALLER_TEAMNORTH.id() || self.f().npc.get().get_id() == NpcId::GNOME_BALLER_TEAMSOUTH.id()) {
            for player in self.f().npc.get().get_view_area().get_players_in_view().each() {
                let range: i32 = 1;
                if !player.within_range_entity_int(&self.f().npc.get(), range) || !player.get_carried_items().has_catalog_id_2(ItemId::GNOME_BALL.id(), &Optional::of(&Some(false))) || !Functions::in_array_object_objects(&player.get_attribute_2(&s("gnomeball_npc"), &Some(-1)).obj(), &arr!([Object::from(-1_i32), Object::from(0_i32)])) {
                    continue;
                }
                self.f().state.set(NpcBehaviorState::TACKLE);
                self.f().target.set(player.up());
                return;
            }
        }
        if self.check_combat_timer(self.f().last_movement.get(), 5 * self.f().tick_factor.get()) && self.check_combat_timer(self.f().npc.get().get_combat_timer(), 5 * self.f().tick_factor.get()) && self.f().npc.get().finished_path() {
            self.f().last_movement.set(System::current_time_millis());
            let rand: i32 = DataConversions::random(0, 1);
            if !self.f().npc.get().is_busy() && rand == 1 && !self.f().npc.get().is_removed() && !self.f().npc.get().is_respawning() {
                let point: Point = self.f().npc.get().walkable_point(&Point::location(self.f().npc.get().get_loc().min_x(), self.f().npc.get().get_loc().min_y()), &Point::location(self.f().npc.get().get_loc().max_x(), self.f().npc.get().get_loc().max_y()));
                self.f().npc.get().walk(point.get_x(), point.get_y());
            }
            if !self.f().npc.get().get_last_opponent().is_null() {
                self.f().npc.get().set_last_opponent(&null());
            }
            if !self.f().npc.get().get_interacting_player().is_null() {
                self.f().npc.get().set_interacting_player(&null());
            }
        }
    }
    pub fn handle_aggro(&self) {
        if self.f().target.get().is_null() || self.f().target.get().is_removed() || self.f().target.get().in_combat() || self.f().npc.get().is_respawning() || self.f().npc.get().is_removed() {
            self.set_roaming();
            return;
        }
        if self.f().target.get().get_x() < self.f().npc.get().get_loc().min_x() - 4 || self.f().target.get().get_x() > self.f().npc.get().get_loc().max_x() + 4 || self.f().target.get().get_y() < self.f().npc.get().get_loc().min_y() - 4 || self.f().target.get().get_y() > self.f().npc.get().get_loc().max_y() + 4 {
            self.set_roaming();
            return;
        }
        if self.f().npc.get().in_combat() && !self.f().npc.get().get_opponent().same(&self.f().target.get()) {
            self.f().npc.get().set_last_opponent(&null());
            self.set_fighting(&self.f().npc.get().get_opponent());
            return;
        }
        self.f().last_movement.set(System::current_time_millis());
        let num_ticks: i32 = if self.f().target.get().get_combat_state() == CombatState::RUNNING { 5 * self.f().tick_factor.get() } else { f64::ceil(640.0 / 640.0) as i32 };
        if self.check_combat_timer(self.f().target.get().get_combat_timer(), num_ticks) {
            self.f().npc.get().walk_to_entity(self.f().target.get().get_x(), self.f().target.get().get_y());
            let checked_point: Point = self.f().npc.get().get_walking_queue().get_next_movement();
            if checked_point.within_range(&self.f().target.get().get_location(), 1) && PathValidation::check_adjacent_distance_5(&self.f().npc.get().get_world(), &checked_point, &self.f().target.get().get_location(), true, false) && !self.f().target.get().in_combat() {
                if self.f().target.get().is_player() && EnchantedCrowns::should_activate(&self.f().target.get().cast::<Player>(), ItemId::CROWN_OF_MIMICRY) && !self.f().target.get().cast::<Player>().get_batch().is_null() && !self.f().target.get().cast::<Player>().get_batch().is_complete() {
                    self.f().target.get().cast::<Player>().player_server_message(MessageType::QUEST, &s("Your crown shines and you dodge an attack!"));
                    self.f().npc.get().set_last_combat_state(CombatState::RUNNING);
                    self.f().target.get().set_combat_timer_1(640 * 5);
                    self.walk_retreat(-3);
                    EnchantedCrowns::use_charge(&self.f().target.get().cast::<Player>(), ItemId::CROWN_OF_MIMICRY);
                } else {
                    self.set_fighting(&self.f().target.get());
                }
            }
        }
    }
    pub fn handle_combat(&self) {
        if self.f().target.get().is_null() || self.f().npc.get().is_respawning() || self.f().npc.get().is_removed() || self.f().target.get().is_removed() {
            self.set_roaming();
        } else if !self.f().npc.get().in_combat() && self.check_combat_timer(self.f().npc.get().get_combat_timer(), 5 * self.f().tick_factor.get()) {
            self.f().npc.get().set_executed_aggro_script(false);
            if self.can_aggro(&self.f().target.get()) && self.f().target.get().same(&self.f().npc.get().get_last_opponent()) {
                if self.f().target.get().is_player() {
                    self.set_chasing_player(&self.f().target.get().cast::<Player>());
                } else {
                    self.set_chasing(&self.f().target.get().cast::<Npc>());
                }
            } else {
                if !self.f().npc.get().is_following() {
                    self.set_roaming();
                }
            }
        }
    }
    pub fn handle_tackle(&self) {
        if self.f().target.get().is_null() || self.f().npc.get().is_respawning() || self.f().npc.get().is_removed() || self.f().target.get().is_removed() || self.f().target.get().in_combat() || self.f().target.get().is_busy() {
            self.set_roaming();
        } else if self.f().target.get().get_x() < self.f().npc.get().get_loc().min_x() - 4 || self.f().target.get().get_x() > self.f().npc.get().get_loc().max_x() + 4 || self.f().target.get().get_y() < self.f().npc.get().get_loc().min_y() - 4 || self.f().target.get().get_y() > self.f().npc.get().get_loc().max_y() + 4 {
            self.set_roaming();
        }
        if self.f().target.get().is_player() {
            self.attempt_tackle(&self.f().npc.get(), &self.f().target.get().cast::<Player>());
            self.tackle_retreat();
        }
    }
    pub fn attempt_tackle(&self, n: &Npc, player: &Player) {
        let other_npc_id: i32 = player.get_attribute_2(&s("gnomeball_npc"), &Some(-1)).unwrap();
        if !Functions::in_array_object_objects(&other_npc_id.obj(), &arr!([Object::from(-1_i32), Object::from(0_i32)])) && self.f().npc.get().get_id() != other_npc_id || player.get_attribute_2(&s("throwing_ball_game"), &Some(false)).unwrap() {
            return;
        }
        player.message(&s("the gnome trys to tackle you"));
        if DataConversions::random(0, 1) == 0 {
            player.player_server_message(MessageType::QUEST, &s("You manage to push him away"));
            Functions::npc_yell(player, &self.f().npc.get(), &arr!([s("grrrrr")]));
            player.inc_exp(Skill::AGILITY().get().id().unwrap(), NpcBehavior::TACKLING_XP().get().at(DataConversions::random(0, 3)), true);
        } else {
            if !Functions::in_array_object_objects(&player.get_attribute_2(&s("gnomeball_npc"), &Some(-1)).obj(), &arr!([Object::from(-1_i32), Object::from(0_i32)])) || player.get_attribute_2(&s("throwing_ball_game"), &Some(false)).unwrap() {
                return;
            }
            player.set_attribute(&s("gnomeball_npc"), &self.f().npc.get().get_id().obj());
            player.get_carried_items().remove(&Item::new(ItemId::GNOME_BALL.id()));
            player.player_server_message(MessageType::QUEST, &s("he takes the ball..."));
            player.player_server_message(MessageType::QUEST, &s("and pushes you to the floor"));
            player.damage(f64::ceil((player.get_skills().get_level(Skill::HITS().get().id().unwrap()) as f64) * 0.05) as i32);
            at_once(Functions::say(player, &s("ouch")));
            Functions::npc_yell(player, &self.f().npc.get(), &arr!([s("yeah")]));
        }
        self.f().last_tackle_attempt.set(System::current_time_millis());
    }
    pub fn retreat(&self) {
        self.retreat_1(-1);
    }
    pub fn retreat_1(&self, time: i32) {
        self.f().state.set(NpcBehaviorState::RETREAT);
        let opponent: Mob = self.f().npc.get().get_opponent();
        if opponent.is_null() {
            return;
        }
        opponent.set_last_opponent(&self.f().npc.get());
        self.f().npc.get().set_last_opponent(&opponent);
        self.f().npc.get().set_combat_timer();
        if opponent.is_player() {
            let victim_player: Player = opponent.cast::<Player>();
            victim_player.reset_all();
            victim_player.message(&s("Your opponent is retreating"));
            ActionSender::send_sound(&victim_player, &s("retreat"));
        }
        self.f().npc.get().set_last_combat_state(CombatState::RUNNING);
        opponent.set_last_combat_state(CombatState::WAITING);
        self.f().npc.get().set_ran_away_timer();
        self.f().npc.get().reset_combat_event();
        self.walk_retreat(time);
    }
    pub fn walk_retreat(&self, time: i32) {
        let mut walk_to: Point = null();
        if time == -1 {
            walk_to = Point::location(DataConversions::random(self.f().npc.get().get_loc().min_x(), self.f().npc.get().get_loc().max_x()), DataConversions::random(self.f().npc.get().get_loc().min_y(), self.f().npc.get().get_loc().max_y()));
        } else {
            let new_x: i32 = self.f().npc.get().get_x() + DataConversions::random(-1, 1) * time;
            let new_y: i32 = self.f().npc.get().get_y() + DataConversions::random(-1, 1) * time;
            walk_to = Point::location(new_x, new_y);
        }
        self.f().npc.get().walk(walk_to.get_x(), walk_to.get_y());
    }
    pub fn tackle_retreat(&self) {
        self.f().state.set(NpcBehaviorState::TACKLE_RETREAT);
        self.f().npc.get().set_last_combat_state(CombatState::RUNNING);
        self.f().target.get().set_last_combat_state(CombatState::WAITING);
        self.f().npc.get().reset_combat_event();
        let walk_to: Point = Point::location(DataConversions::random(self.f().npc.get().get_loc().min_x(), self.f().npc.get().get_loc().max_x()), DataConversions::random(self.f().npc.get().get_loc().min_y(), self.f().npc.get().get_loc().max_y()));
        self.f().npc.get().walk(walk_to.get_x(), walk_to.get_y());
    }
    pub fn aggressive_check(&self, target: &Mob) -> bool {
        let both_in_wilderness: bool = target.get_location().in_wilderness() && self.f().npc.get().get_location().in_wilderness();
        let level_meets_standard: bool = target.get_combat_level() < self.f().npc.get().get_npc_combat_level() * 2 + 1;
        return self.f().npc.get().get_def().is_aggressive() && (level_meets_standard || both_in_wilderness);
    }
    pub fn can_aggro(&self, target: &Mob) -> bool {
        let out_of_bounds: bool = !target.get_location().in_bounds(self.f().npc.get().get_loc().f().min_x.get() - 4, self.f().npc.get().get_loc().f().min_y.get() - 4, self.f().npc.get().get_loc().f().max_x.get() + 4, self.f().npc.get().get_loc().f().max_y.get() + 4);
        let target_in_combat: bool = target.in_combat();
        let is_player: bool = target.is::<Player>();
        let last_login: bool = is_player && self.check_combat_timer(target.cast::<Player>().get_last_login(), 5);
        let num_ticks: i32 = if target.get_combat_state() == CombatState::RUNNING { 5 } else { (f64::ceil(640.0 / 640.0) - 1.0) as i32 };
        let target_combat_timeout_exceeded: bool = self.check_combat_timer(target.get_combat_timer(), num_ticks);
        let is_aggressive: bool = self.aggressive_check(target);
        let impervious: bool = is_player && (target.cast::<Player>().is_invulnerable_to(&self.f().npc.get()) || target.cast::<Player>().is_invisible_to(&self.f().npc.get()));
        return is_aggressive && !impervious && !out_of_bounds && !target_in_combat && last_login && target_combat_timeout_exceeded;
    }
    pub fn is_chasing(&self) -> bool {
        return self.f().state.get() == NpcBehaviorState::AGGRO;
    }
    pub fn set_chasing_player(&self, player: &Player) {
        self.f().state.set(NpcBehaviorState::AGGRO);
        self.f().target.set(player.up());
    }
    pub fn set_chasing(&self, npc: &Npc) {
        self.f().state.set(NpcBehaviorState::AGGRO);
        self.f().target.set(npc.up());
    }
    pub fn check_combat_timer(&self, timer: i64, ticks: i32) -> bool {
        return System::current_time_millis() - timer >= ((640 * ticks) as i64);
    }
    pub fn set_roaming(&self) {
        self.f().npc.get().set_executed_aggro_script(false);
        self.f().target.set(null());
        self.f().state.set(NpcBehaviorState::ROAM);
    }
    pub fn set_fighting(&self, target: &Mob) {
        self.f().npc.get().start_combat(target);
        self.f().state.set(NpcBehaviorState::COMBAT);
    }
    pub fn should_retreat(&self, npc: &Npc) -> bool {
        if npc.get_world().get_server().get_constants().get_retreats().f().npc_data.get().contains_key(&Some(npc.get_id())) {
            return npc.get_skills().get_level(Skill::HITS().get().id().unwrap()) <= npc.get_world().get_server().get_constants().get_retreats().f().npc_data.get().get(&Some(npc.get_id())).unwrap();
        }
        return false;
    }
}

java_enum! {
    pub NpcBehaviorState(NpcBehaviorStateFields) "com.openrsc.server.model.entity.npc.NpcBehavior$State" [] {
    }
    constants {
        ROAM = 0 => |it| it.init();
        AGGRO = 1 => |it| it.init();
        COMBAT = 2 => |it| it.init();
        RETREAT = 3 => |it| it.init();
        TACKLE = 4 => |it| it.init();
        TACKLE_RETREAT = 5 => |it| it.init();
    }
}

impl NpcBehaviorState {
    pub fn init(&self) {
    }
}
