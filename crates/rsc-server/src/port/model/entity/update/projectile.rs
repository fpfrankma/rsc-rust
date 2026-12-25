// Translated from com.openrsc.server.model.entity.update.Projectile by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Projectile(ProjectileFields): Obj, "com.openrsc.server.model.entity.update.Projectile" [] {
        caster: Mob,
        type_: i32,
        victim: Mob,
    }
    methods {
    }
}

impl Projectile {
    pub fn new(caster: &Mob, victim: &Mob, type_: i32) -> Self {
        let this = Self::create();
        this.init(caster, victim, type_);
        this
    }
    pub fn init(&self, caster: &Mob, victim: &Mob, type_: i32) {
        self.f().caster.set(caster.clone());
        self.f().victim.set(victim.clone());
        self.f().type_.set(type_);
    }
    pub fn get_caster(&self) -> Mob {
        return self.f().caster.get();
    }
    pub fn get_type(&self) -> i32 {
        return self.f().type_.get();
    }
    pub fn get_victim(&self) -> Mob {
        return self.f().victim.get();
    }
}
