// Translated from com.openrsc.server.event.rsc.impl.projectile.ProjectileEvent by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub ProjectileEvent(ProjectileEventFields): SingleTickEvent, "com.openrsc.server.event.rsc.impl.projectile.ProjectileEvent" [] {
        caster: Mob,
        opponent: Mob,
        damage: i32,
        type_: i32,
        canceled: bool,
        should_chase: bool,
    }
    methods {
        SINGLE_TICK_EVENT_ACTION: fn(&Obj) = |this| ProjectileEvent::of(this).projectile_event_action();
    }
}

impl ProjectileEvent {
    pub fn new(world: &World, caster: &Mob, opponent: &Mob, damage: i32, type_: i32) -> Self {
        let this = Self::create();
        this.init(world, caster, opponent, damage, type_);
        this
    }
    pub fn init(&self, world: &World, caster: &Mob, opponent: &Mob, damage: i32, type_: i32) {
        self.init_6(world, caster, opponent, damage, type_, true);
    }
    pub fn new_6(world: &World, caster: &Mob, opponent: &Mob, damage: i32, type_: i32, set_chasing: bool) -> Self {
        let this = Self::create();
        this.init_6(world, caster, opponent, damage, type_, set_chasing);
        this
    }
    pub fn init_6(&self, world: &World, caster: &Mob, opponent: &Mob, damage: i32, type_: i32, set_chasing: bool) {
        self.init_7(world, caster, opponent, damage, type_, set_chasing, DuplicationStrategy::ONE_PER_MOB);
    }
    pub fn new_7(world: &World, caster: &Mob, opponent: &Mob, damage: i32, type_: i32, set_chasing: bool, duplication_strategy: DuplicationStrategy) -> Self {
        let this = Self::create();
        this.init_7(world, caster, opponent, damage, type_, set_chasing, duplication_strategy);
        this
    }
    pub fn init_7(&self, world: &World, caster: &Mob, opponent: &Mob, damage: i32, type_: i32, set_chasing: bool, duplication_strategy: DuplicationStrategy) {
        SingleTickEvent::init_5(self, world, caster, 1, &s("Projectile Event"), duplication_strategy);
        self.f().caster.set(caster.clone());
        self.f().opponent.set(opponent.clone());
        self.f().damage.set(damage);
        self.f().type_.set(type_);
        self.f().should_chase.set(set_chasing);
        self.send_projectile(caster, opponent);
        if caster.is_player() && opponent.is_player() {
            let opp_player: Player = opponent.cast::<Player>();
            let caster_player: Player = caster.cast::<Player>();
            if !caster_player.get_duel().is_duel_active() {
                caster_player.set_skulled_on(&opp_player);
            }
            let caster_name: Str = caster_player.get_username();
            opp_player.message(&cat!("Warning! ", caster_name, " is shooting at you!"));
        }
    }
    pub fn send_projectile(&self, caster: &Mob, opponent: &Mob) {
        let projectile: Projectile = Projectile::new(caster, opponent, self.f().type_.get());
        caster.get_update_flags().set_projectile(&projectile);
    }
    pub fn action(&self) {
        match self.find::<fn(&Obj)>(SINGLE_TICK_EVENT_ACTION) {
            Some(found) => found(self.obj_ref()),
            None => self.projectile_event_action(),
        }
    }
    pub fn projectile_event_action(&self) {
        if !self.f().canceled.get() && self.f().caster.get().within_range_entity_int(&self.f().opponent.get(), 15) {
            self.projectile_damage();
            if self.f().opponent.get().is_player() {
                if self.f().opponent.get().cast::<Player>().get_carried_items().get_equipment().has_equipped(ItemId::RING_OF_RECOIL.id()) {
                    self.recoil_damage(&self.f().opponent.get().cast::<Player>(), &self.f().caster.get(), self.f().damage.get());
                } else if self.f().opponent.get().get_skills().get_level(Skill::HITS().get().id().unwrap()) > 0 {
                    if self.f().opponent.get().cast::<Player>().check_ring_of_life(&self.f().caster.get()) {
                        return;
                    }
                }
            }
        }
    }
    pub fn recoil_damage(&self, opponent: &Player, caster: &Mob, damage: i32) {
        let mut reflected_damage: i32 = damage / 10 + (if damage > 0 { 1 } else { 0 });
        if reflected_damage == 0 {
            return;
        }
        if opponent.get_cache().has_key(&s("ringofrecoil")) {
            let ring_check: i32 = opponent.get_cache().get_int(&s("ringofrecoil"));
            if 40 - ring_check <= reflected_damage {
                reflected_damage = 40 - ring_check;
                opponent.get_cache().remove(&s("ringofrecoil"));
                opponent.get_carried_items().shatter(&Item::new(ItemId::RING_OF_RECOIL.id()));
            } else {
                opponent.get_cache().set(&s("ringofrecoil"), ring_check + reflected_damage);
            }
        } else {
            opponent.get_cache().put(&s("ringofrecoil"), &reflected_damage.obj());
            opponent.message(&s("You start a new ring of recoil"));
        }
        caster.get_skills().subtract_level_3(Skill::HITS().get().id().unwrap(), reflected_damage, false);
        caster.get_update_flags().set_damage(&Damage::new(caster, reflected_damage));
        if caster.get_skills().get_level(Skill::HITS().get().id().unwrap()) <= 0 {
            if self.f().type_.get() == 2 || self.f().type_.get() == 5 {
                opponent.reset_range();
            }
            caster.killed_by(opponent);
        } else {
            if caster.is_player() {
                caster.cast::<Player>().check_ring_of_life(opponent);
            }
        }
    }
    pub fn projectile_damage(&self) {
        if self.f().caster.get().is_player() && self.f().opponent.get().is_removed() && self.f().type_.get() == 2 {
            self.f().caster.get().reset_range();
        }
        let last_hits: i32 = self.f().opponent.get().get_level(Skill::HITS().get().id().unwrap());
        self.f().opponent.get().get_skills().subtract_level_3(Skill::HITS().get().id().unwrap(), self.f().damage.get(), false);
        self.f().opponent.get().get_update_flags().set_damage(&Damage::new(&self.f().opponent.get(), self.f().damage.get()));
        if self.f().caster.get().is_player() {
            let caster_player: Player = self.f().caster.get().cast::<Player>();
            if self.f().opponent.get().is_npc() {
                let npc: Npc = self.f().opponent.get().cast::<Npc>();
                if self.f().type_.get() == 1 || self.f().type_.get() == 4 {
                    self.f().damage.set(i32::min(self.f().damage.get(), last_hits));
                    npc.add_mage_damage(&caster_player, self.f().damage.get());
                } else if self.f().type_.get() == 2 || self.f().type_.get() == 5 {
                    self.f().damage.set(i32::min(self.f().damage.get(), last_hits));
                    npc.add_range_damage(&caster_player, self.f().damage.get());
                }
            }
        }
        if self.f().opponent.get().is_player() {
            let affected_player: Player = self.f().opponent.get().cast::<Player>();
            ActionSender::send_stat(&affected_player, Skill::HITS().get().id().unwrap());
        }
        if self.f().opponent.get().get_skills().get_level(Skill::HITS().get().id().unwrap()) <= 0 {
            if self.f().caster.get().is_player() {
                let player: Player = self.f().caster.get().cast::<Player>();
                if self.f().type_.get() == 2 || self.f().type_.get() == 5 {
                    player.reset_range();
                }
            }
            if self.f().opponent.get().is_npc() && self.f().caster.get().is_player() {
                let player_caster: Player = self.f().caster.get().cast::<Player>();
                let npc_opponent: Npc = self.f().opponent.get().cast::<Npc>();
                npc_opponent.killed_by(&player_caster);
            } else if self.f().opponent.get().is_player() && self.f().caster.get().is_player() {
                let player_caster: Player = self.f().caster.get().cast::<Player>();
                let player_opponent: Player = self.f().opponent.get().cast::<Player>();
                player_opponent.killed_by(&player_caster);
            } else {
                self.f().opponent.get().killed_by(&self.f().caster.get());
            }
        } else {
            if self.f().opponent.get().is_npc() && self.f().caster.get().is_player() {
                let npc: Npc = self.f().opponent.get().cast::<Npc>();
                let player: Player = self.f().caster.get().cast::<Player>();
                if !npc.is_chasing() && !npc.in_combat() && npc.get_combat_state() != CombatState::RUNNING && self.f().should_chase.get() {
                    npc.set_chasing(&player);
                }
            }
        }
    }
    pub fn set_canceled(&self, b: bool) {
        self.f().canceled.set(b);
    }
}
