// Translated from com.openrsc.server.event.rsc.impl.combat.CombatEvent by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub CombatEvent(CombatEventFields): GameTickEvent, "com.openrsc.server.event.rsc.impl.combat.CombatEvent" [] {
        attacker_mob: Mob,
        defender_mob: Mob,
        round_number: i32,
        is_pv_p_combat: bool,
        force_two_tick_rounds: bool,
    }
    methods {
        GAME_TICK_EVENT_RUN: fn(&Obj) = |this| CombatEvent::of(this).run();
    }
}

impl CombatEvent {
    pub fn new(world: &World, attacker: &Mob, defender: &Mob) -> Self {
        let this = Self::create();
        this.init(world, attacker, defender);
        this
    }
    pub fn init(&self, world: &World, attacker: &Mob, defender: &Mob) {
        GameTickEvent::init(self, world, &null(), 0, &s("Combat Event"), DuplicationStrategy::ONE_PER_MOB);
        self.f().round_number.set(0);
        self.f().is_pv_p_combat.set(false);
        self.f().force_two_tick_rounds.set(false);
        self.f().attacker_mob.set(attacker.clone());
        self.f().defender_mob.set(defender.clone());
        self.f().attacker_mob.get().reset_ran_away_timer();
        self.f().defender_mob.get().reset_ran_away_timer();
        if self.f().attacker_mob.get().is_player() && self.f().defender_mob.get().is_player() {
            self.f().is_pv_p_combat.set(true);
        }
        if self.f().attacker_mob.get().is_npc() && self.f().defender_mob.get().is_player() {
            self.f().force_two_tick_rounds.set(true);
        }
        if self.f().is_pv_p_combat.get() {
            if self.f().attacker_mob.get().cast::<Player>().get_duel().is_dueling() {
                self.f().force_two_tick_rounds.set(true);
            } else {
                for cur_pid in PidShuffler::pidProcessingOrder().get().each() {
                    let p: Player = self.get_world().get_player(cur_pid);
                    if p.same(&self.f().attacker_mob.get()) {
                        self.f().force_two_tick_rounds.set(true);
                        break;
                    }
                    if p.same(&self.f().defender_mob.get()) {
                        break;
                    }
                }
            }
        }
        attacker.get_world().get_server().get_combat_script_loader().check_and_execute_on_start_combat_script(attacker, defender);
        if attacker.is_npc() {
            attacker.cast::<Npc>().set_executed_aggro_script(false);
        } else if defender.is_npc() {
            defender.cast::<Npc>().set_executed_aggro_script(false);
        }
    }
    pub fn on_death(&self, killed: &Mob, killer: &Mob) {
        killed.set_last_combat_state(CombatState::LOST);
        killer.set_last_combat_state(CombatState::WON);
        if killed.is_player() && killer.is_player() {
            let skills_dist: Array<i32> = Array::<i32>::new(Skill::max_id(&arr!([Skill::ATTACK().get().name(), Skill::DEFENSE().get().name(), Skill::STRENGTH().get().name(), Skill::HITS().get().name()])) + 1);
            let player_killer: Player = killer.cast::<Player>();
            let player_killed: Player = killed.cast::<Player>();
            let exp: i32 = Formulae::combat_experience(&player_killed);
            match player_killer.get_combat_style() {
                ConstantsSkills::CONTROLLED_MODE => {
                    for skill_id in arr!([Skill::ATTACK().get().id().unwrap(), Skill::DEFENSE().get().id().unwrap(), Skill::STRENGTH().get().id().unwrap()]).each() {
                        skills_dist.set(skill_id, 1);
                    }
                }
                ConstantsSkills::AGGRESSIVE_MODE => {
                    skills_dist.set(Skill::STRENGTH().get().id().unwrap(), 3);
                }
                ConstantsSkills::ACCURATE_MODE => {
                    skills_dist.set(Skill::ATTACK().get().id().unwrap(), 3);
                }
                ConstantsSkills::DEFENSIVE_MODE => {
                    skills_dist.set(Skill::DEFENSE().get().id().unwrap(), 3);
                }
                _ => {}
            }
            skills_dist.set(Skill::HITS().get().id().unwrap(), 1);
            player_killer.inc_exp_ints_int_boolean(&skills_dist, exp, true);
        }
        killer.set_kill_type(KillType::COMBAT);
        killed.killed_by(killer);
        if killer.is_player() {
            self.update_party(&killer.cast::<Player>());
        }
    }
    pub fn run(&self) {
        let mut delay_ticks: i32 = 0;
        let mut hitter: Mob = null();
        let mut target: Mob = null();
        if ({ let was = self.f().round_number.get(); self.f().round_number.add(1); was }) % 2 == 0 {
            hitter = self.f().attacker_mob.get();
            target = self.f().defender_mob.get();
            delay_ticks = 3;
        } else {
            hitter = self.f().defender_mob.get();
            target = self.f().attacker_mob.get();
            delay_ticks = 1;
        }
        if self.f().force_two_tick_rounds.get() {
            delay_ticks = 2;
        }
        self.set_delay_ticks(delay_ticks as i64);
        if !self.combat_can_continue() {
            hitter.set_last_combat_state(CombatState::ERROR);
            target.set_last_combat_state(CombatState::ERROR);
            self.reset_combat();
        } else {
            if hitter.is_npc() && hitter.cast::<Npc>().get_behavior().should_retreat(&hitter.cast::<Npc>()) && target.get_hits_made() >= 3 {
                hitter.cast::<Npc>().get_behavior().retreat();
                return;
            }
            let mut damage: i32 = 0;
            damage = CombatFormula::do_melee_damage(&hitter, &target);
            self.inflict_damage(&hitter, &target, damage);
            if target.is_player() {
                if target.cast::<Player>().get_carried_items().get_equipment().has_equipped(ItemId::RING_OF_RECOIL.id()) {
                    let mut reflected_damage: i32 = damage / 10 + (if damage > 0 { 1 } else { 0 });
                    if reflected_damage == 0 {
                        return;
                    }
                    if target.cast::<Player>().get_cache().has_key(&s("ringofrecoil")) {
                        let ring_check: i32 = target.cast::<Player>().get_cache().get_int(&s("ringofrecoil"));
                        if 40 - ring_check <= reflected_damage {
                            reflected_damage = 40 - ring_check;
                            target.cast::<Player>().get_cache().remove(&s("ringofrecoil"));
                            target.cast::<Player>().get_carried_items().shatter(&Item::new(ItemId::RING_OF_RECOIL.id()));
                        } else {
                            target.cast::<Player>().get_cache().set(&s("ringofrecoil"), ring_check + reflected_damage);
                        }
                    } else {
                        target.cast::<Player>().get_cache().put(&s("ringofrecoil"), &reflected_damage.obj());
                        target.cast::<Player>().message(&s("You start a new ring of recoil"));
                    }
                    self.inflict_damage(&target, &hitter, reflected_damage);
                }
            }
        }
    }
    pub fn inflict_damage(&self, hitter: &Mob, target: &Mob, damage: i32) {
        let mut damage = damage;
        hitter.inc_hits_made();
        if target.is_player() {
            let target_player: Player = target.cast::<Player>();
            hitter.get_world().get_server().get_combat_script_loader().check_and_execute_combat_side_effect_script(hitter, target);
            if hitter.is_npc() {
                if target_player.get_prayers().is_prayer_activated(Prayers::PARALYZE_MONSTER) {
                    return;
                } else {
                    hitter.get_world().get_server().get_combat_script_loader().check_and_execute_combat_script(hitter, target);
                }
            }
        }
        let last_hits: i32 = target.get_level(Skill::HITS().get().id().unwrap());
        target.get_skills().subtract_level_3(Skill::HITS().get().id().unwrap(), damage, false);
        target.get_update_flags().set_damage(&Damage::new(target, damage));
        if target.is_npc() && hitter.is_player() {
            let n: Npc = target.cast::<Npc>();
            let player: Player = hitter.cast::<Player>();
            damage = i32::min(damage, last_hits);
            n.add_combat_damage(&player, damage);
        }
        if target.is_player() {
            self.send_sound(&target.cast::<Player>(), hitter, damage > 0);
            self.update_party(&target.cast::<Player>());
        }
        if hitter.is_player() {
            self.send_sound(&hitter.cast::<Player>(), target, damage > 0);
            self.update_party(&hitter.cast::<Player>());
        }
        if target.get_skills().get_level(Skill::HITS().get().id().unwrap()) > 0 {
            let mut ring_of_life_script: bool = false;
            if target.is_player() {
                let player: Player = target.cast::<Player>();
                ring_of_life_script = !player.get_duel().is_duel_active() && player.check_ring_of_life(hitter);
            }
            if target.is_npc() || ring_of_life_script {
                target.get_world().get_server().get_combat_script_loader().check_and_execute_combat_script(hitter, target);
            }
        } else {
            self.on_death(target, hitter);
        }
    }
    pub fn send_sound(&self, player: &Player, mob: &Mob, damaged: bool) {
        let mut combat_sound: Str = null();
        let is_npc: bool = mob.is_npc();
        let is_player: bool = mob.is_player();
        if is_player || DataConversions::in_array(&Constants::ARMOR_NPCS().get(), mob.cast::<Npc>().get_id()) {
            combat_sound = if damaged { s("combat2b") } else { s("combat2a") };
        } else if is_npc && DataConversions::in_array(&Constants::UNDEAD_NPCS().get(), mob.cast::<Npc>().get_id()) {
            combat_sound = if damaged { s("combat3b") } else { s("combat3a") };
        } else {
            combat_sound = if damaged { s("combat1b") } else { s("combat1a") };
        }
        ActionSender::send_sound(player, &combat_sound);
    }
    pub fn update_party(&self, player: &Player) {
    }
    pub fn reset_combat(&self) {
        if GameTickEvent::f(self).running.get() {
            if !self.f().defender_mob.get().is_null() {
                if self.f().defender_mob.get().is_player() {
                    let player: Player = self.f().defender_mob.get().cast::<Player>();
                    player.reset_all();
                }
                self.f().defender_mob.get().set_opponent(&null());
                self.f().defender_mob.get().set_combat_event(&null());
                self.f().defender_mob.get().set_hits_made(0);
                self.f().defender_mob.get().set_sprite(4);
                self.f().defender_mob.get().set_combat_timer();
                self.f().defender_mob.get().face_2(self.f().defender_mob.get().get_x(), self.f().defender_mob.get().get_y() - 1);
            }
            if !self.f().attacker_mob.get().is_null() {
                if self.f().attacker_mob.get().is_player() {
                    let player: Player = self.f().attacker_mob.get().cast::<Player>();
                    player.reset_all();
                }
                self.f().attacker_mob.get().set_opponent(&null());
                self.f().attacker_mob.get().set_combat_event(&null());
                self.f().attacker_mob.get().set_hits_made(0);
                self.f().attacker_mob.get().set_sprite(4);
                self.f().attacker_mob.get().set_combat_timer();
                self.f().attacker_mob.get().face_2(self.f().attacker_mob.get().get_x(), self.f().attacker_mob.get().get_y() - 1);
            }
        } else {
            if !self.f().defender_mob.get().is_null() {
                self.f().defender_mob.get().set_opponent(&null());
                self.f().defender_mob.get().set_combat_event(&null());
                self.f().defender_mob.get().set_hits_made(0);
                if self.f().defender_mob.get().get_sprite() > 7 {
                    self.f().defender_mob.get().set_sprite(4);
                    self.f().defender_mob.get().face_2(self.f().defender_mob.get().get_x(), self.f().defender_mob.get().get_y() - 1);
                }
            }
            if !self.f().attacker_mob.get().is_null() {
                self.f().attacker_mob.get().set_opponent(&null());
                self.f().attacker_mob.get().set_combat_event(&null());
                self.f().attacker_mob.get().set_hits_made(0);
                if self.f().attacker_mob.get().get_sprite() > 7 {
                    self.f().attacker_mob.get().set_sprite(4);
                    self.f().attacker_mob.get().face_2(self.f().attacker_mob.get().get_x(), self.f().attacker_mob.get().get_y() - 1);
                }
            }
        }
        self.stop();
    }
    pub fn combat_can_continue(&self) -> bool {
        let removed: bool = self.f().attacker_mob.get().is_removed() || self.f().defender_mob.get().is_removed();
        let next_to_victim: bool = self.f().attacker_mob.get().get_location().obj().equals(&self.f().defender_mob.get().get_location().obj());
        if self.f().defender_mob.get().is_npc() && self.f().attacker_mob.get().is_npc() {
            return !removed && next_to_victim && GameTickEvent::f(self).running.get();
        }
        let both_logged_in: bool = self.f().attacker_mob.get().is_player() && self.f().attacker_mob.get().cast::<Player>().logged_in() || self.f().defender_mob.get().is_player() && self.f().defender_mob.get().cast::<Player>().logged_in();
        let respawning: bool = self.f().attacker_mob.get().is_npc() && self.f().attacker_mob.get().cast::<Npc>().is_respawning() || self.f().defender_mob.get().is_npc() && self.f().defender_mob.get().cast::<Npc>().is_respawning();
        return both_logged_in && !removed && !respawning && next_to_victim && GameTickEvent::f(self).running.get();
    }
    pub fn get_attacker(&self) -> Mob {
        return self.f().attacker_mob.get();
    }
    pub fn get_victim(&self) -> Mob {
        return self.f().defender_mob.get();
    }
}
