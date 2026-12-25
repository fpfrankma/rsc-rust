// Translated from com.openrsc.server.event.rsc.impl.projectile.BallProjectileEvent by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub BallProjectileEvent(BallProjectileEventFields): BenignProjectileEvent, "com.openrsc.server.event.rsc.impl.projectile.BallProjectileEvent" [] {
    }
    methods {
        SINGLE_TICK_EVENT_ACTION: fn(&Obj) = |this| BallProjectileEvent::of(this).action();
    }
}

impl BallProjectileEvent {
    pub fn init(&self, world: &World, caster: &Mob, opponent: &Mob, type_: i32) {
        BenignProjectileEvent::init(self, world, caster, opponent, 0, type_);
    }
    pub fn action(&self) {
        if !BenignProjectileEvent::f(self).canceled.get() {
            self.do_spell();
        }
    }
    pub fn do_spell(&self) {
        match self.find::<fn(&Obj)>(BALL_PROJECTILE_EVENT_DO_SPELL) {
            Some(found) => found(self.obj_ref()),
            None => missing("event.rsc.impl.projectile.BallProjectileEvent.doSpell()"),
        }
    }
}
