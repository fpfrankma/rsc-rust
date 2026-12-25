// Translated from com.openrsc.server.event.rsc.impl.projectile.CustomProjectileEvent by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub CustomProjectileEvent(CustomProjectileEventFields): ProjectileEvent, "com.openrsc.server.event.rsc.impl.projectile.CustomProjectileEvent" [] {
    }
    methods {
        SINGLE_TICK_EVENT_ACTION: fn(&Obj) = |this| CustomProjectileEvent::of(this).action();
    }
}

impl CustomProjectileEvent {
    pub fn init(&self, world: &World, caster: &Mob, opponent: &Mob, type_: i32) {
        self.init_5(world, caster, opponent, type_, true);
    }
    pub fn init_5(&self, world: &World, caster: &Mob, opponent: &Mob, type_: i32, set_chasing: bool) {
        ProjectileEvent::init_6(self, world, caster, opponent, 0, type_, set_chasing);
    }
    pub fn action(&self) {
        if !ProjectileEvent::f(self).canceled.get() {
            self.do_spell();
            if ProjectileEvent::f(self).opponent.get().is_npc() && ProjectileEvent::f(self).caster.get().is_player() {
                let npc: Npc = ProjectileEvent::f(self).opponent.get().cast::<Npc>();
                let player: Player = ProjectileEvent::f(self).caster.get().cast::<Player>();
                if !npc.is_chasing() && !npc.in_combat() && npc.get_combat_state() != CombatState::RUNNING && ProjectileEvent::f(self).should_chase.get() {
                    npc.set_chasing(&player);
                }
            }
        }
    }
    pub fn do_spell(&self) {
        match self.find::<fn(&Obj)>(CUSTOM_PROJECTILE_EVENT_DO_SPELL) {
            Some(found) => found(self.obj_ref()),
            None => missing("event.rsc.impl.projectile.CustomProjectileEvent.doSpell()"),
        }
    }
}
