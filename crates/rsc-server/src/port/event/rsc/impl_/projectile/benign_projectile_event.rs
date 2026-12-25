// Translated from com.openrsc.server.event.rsc.impl.projectile.BenignProjectileEvent by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub BenignProjectileEvent(BenignProjectileEventFields): SingleTickEvent, "com.openrsc.server.event.rsc.impl.projectile.BenignProjectileEvent" [] {
        caster: Mob,
        opponent: Mob,
        damage: i32,
        type_: i32,
        canceled: bool,
    }
    methods {
        SINGLE_TICK_EVENT_ACTION: fn(&Obj) = |this| BenignProjectileEvent::of(this).benign_projectile_event_action();
    }
}

impl BenignProjectileEvent {
    pub fn new(world: &World, caster: &Mob, opponent: &Mob, damage: i32, type_: i32) -> Self {
        let this = Self::create();
        this.init(world, caster, opponent, damage, type_);
        this
    }
    pub fn init(&self, world: &World, caster: &Mob, opponent: &Mob, damage: i32, type_: i32) {
        SingleTickEvent::init(self, world, caster, 1, &s("Benign Projectile Event"));
        self.f().caster.set(caster.clone());
        self.f().opponent.set(opponent.clone());
        self.f().damage.set(damage);
        self.f().type_.set(type_);
        if caster.is_player() && opponent.is_player() {
            caster.set_attribute(&s("benignprojectile"), &self.obj());
            opponent.set_attribute(&s("benignprojectile"), &self.obj());
        }
        self.send_projectile(caster, opponent);
    }
    pub fn send_projectile(&self, caster: &Mob, opponent: &Mob) {
        let projectile: Projectile = Projectile::new(caster, opponent, self.f().type_.get());
        caster.get_update_flags().set_projectile(&projectile);
    }
    pub fn action(&self) {
        match self.find::<fn(&Obj)>(SINGLE_TICK_EVENT_ACTION) {
            Some(found) => found(self.obj_ref()),
            None => self.benign_projectile_event_action(),
        }
    }
    pub fn benign_projectile_event_action(&self) {
        if self.f().caster.get().is_player() && self.f().opponent.get().is_player() {
            self.f().caster.get().remove_attribute(&s("benignprojectile"));
            self.f().opponent.get().remove_attribute(&s("benignprojectile"));
        }
    }
}
