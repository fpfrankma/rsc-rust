// Translated from com.openrsc.server.event.rsc.impl.projectile.ProjectileFailureReason by tools/translate. Do not edit.

use crate::prelude::*;

java_enum! {
    pub ProjectileFailureReason(ProjectileFailureReasonFields) "com.openrsc.server.event.rsc.impl.projectile.ProjectileFailureReason" [] {
        text: Str,
    }
    constants {
        HANDLED_BY_PLUGIN = 0 => |it| it.init(&null());
        OUT_OF_AMMO = 1 => |it| it.init(&s("I've run out of ammo!"));
        BOLTS_TOO_POWERFUL = 2 => |it| it.init(&s("Your bolts are too powerful for your crossbow."));
        ARROWS_TOO_POWERFUL = 3 => |it| it.init(&s("Your arrows are too powerful for your Bow."));
        NOT_ENOUGH_AMMO_BOLTS = 4 => |it| it.init(&s("You don't have enough ammo in your bolt holder"));
        NOT_ENOUGH_AMMO_ARROWS = 5 => |it| it.init(&s("You don't have enough ammo in your quiver"));
        BOLTS_WONT_FIT_DRAGON_CROSSBOW = 6 => |it| it.init(&s("Your bolts will not fit in the dragon crossbow."));
        ARROWS_WONT_FIT_DRAGON_LONGBOW = 7 => |it| it.init(&s("Your arrows will not fit the dragon longbow."));
        CANT_FIRE_ARROWS_WITH_CROSSBOW = 8 => |it| it.init(&s("You can't fire arrows with a crossbow"));
        CANT_FIRE_BOLTS_WITH_BOW = 9 => |it| it.init(&s("You can't fire bolts with a bow"));
        CANT_GET_CLOSE_ENOUGH = 10 => |it| it.init(&s("I can't get close enough"));
        CANT_GET_CLEAR_SHOT = 11 => |it| it.init(&s("I can't get a clear shot from here"));
        NO_AMMO_EQUIPPED = 12 => |it| it.init(&s("you don't have any ammo equipped"));
    }
}

impl ProjectileFailureReason {
    pub fn init(&self, text: &Str) {
        self.f().text.set(text.clone());
    }
    pub fn get_text(&self) -> Str {
        return self.f().text.get();
    }
}
