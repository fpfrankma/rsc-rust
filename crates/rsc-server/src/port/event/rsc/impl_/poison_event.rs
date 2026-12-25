// Translated from com.openrsc.server.event.rsc.impl.PoisonEvent by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub PoisonEvent(PoisonEventFields): GameTickEvent, "com.openrsc.server.event.rsc.impl.PoisonEvent" [] {
        mob: Mob,
        poison_power: i32,
    }
    methods {
        GAME_TICK_EVENT_RUN: fn(&Obj) = |this| PoisonEvent::of(this).run();
    }
}

impl PoisonEvent {
    pub fn new(world: &World, owner: &Mob, poison_power: i32) -> Self {
        let this = Self::create();
        this.init(world, owner, poison_power);
        this
    }
    pub fn init(&self, world: &World, owner: &Mob, poison_power: i32) {
        GameTickEvent::init(self, world, owner, 32, &s("Poison Event"), DuplicationStrategy::ALLOW_MULTIPLE);
        self.f().mob.set(owner.clone());
        self.f().poison_power.set(poison_power);
    }
    pub fn run(&self) {
        if self.f().poison_power.get() < 10 {
            self.f().mob.get().cure();
            return;
        }
        let poison_damage: f64 = Math::round_f32((self.f().poison_power.get() / 10) as f32) as f64;
        let damage: i32 = poison_damage as i32;
        self.f().poison_power.sub(2);
        if self.f().mob.get().is_player() {
            let player: Player = self.f().mob.get().cast::<Player>();
            player.message(&cat!("@gr3@You @gr2@are @gr1@poisioned! @gr2@You @gr3@lose @gr2@", damage, " @gr1@health."));
            player.get_cache().set(&s("poisoned"), self.f().poison_power.get());
        }
        self.f().mob.get().damage(damage);
    }
    pub fn set_poison_power(&self, int1: i32) {
        self.f().poison_power.set(int1);
    }
}
