// Translated from com.openrsc.server.model.world.region.TileValue by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub TileValue(TileValueFields): Obj, "com.openrsc.server.model.world.region.TileValue" [] {
        traversal_mask: i8,
        diag_wall_val: i16,
        horizontal_wall_val: i8,
        overlay: i8,
        vertical_wall_val: i8,
        elevation: i8,
        projectile_allowed: bool,
        original_projectile_allowed: bool,
    }
    methods {
        TO_STRING: fn(&Obj) -> Str = |this| TileValue::of(this).to_string();
    }
}

impl TileValue {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        self.f().traversal_mask.set(CollisionFlag::FULL_BLOCK as i8);
        self.f().diag_wall_val.set(0);
        self.f().horizontal_wall_val.set(0);
        self.f().overlay.set(0);
        self.f().vertical_wall_val.set(0);
        self.f().elevation.set(0);
        self.f().projectile_allowed.set(false);
        self.f().original_projectile_allowed.set(false);
    }
    pub fn to_string(&self) -> Str {
        return cat!("TileValue{traversalMask=", self.f().traversal_mask.get(), ", diagWallVal=", self.f().diag_wall_val.get(), ", horizontalWallVal=", self.f().horizontal_wall_val.get(), ", overlay=", self.f().overlay.get(), ", verticalWallVal=", self.f().vertical_wall_val.get(), ", elevation=", self.f().elevation.get(), ", projectileAllowed=", self.f().projectile_allowed.get(), ", originalProjectileAllowed=", self.f().original_projectile_allowed.get(), ch('}'));
    }
    pub fn equals(&self, other: &TileValue) -> bool {
        return (self.f().traversal_mask.get() as i32) == (other.f().traversal_mask.get() as i32) && (self.f().diag_wall_val.get() as i32) == (other.f().diag_wall_val.get() as i32) && (self.f().horizontal_wall_val.get() as i32) == (other.f().horizontal_wall_val.get() as i32) && (self.f().overlay.get() as i32) == (other.f().overlay.get() as i32) && (self.f().vertical_wall_val.get() as i32) == (other.f().vertical_wall_val.get() as i32) && (self.f().elevation.get() as i32) == (other.f().elevation.get() as i32) && self.f().projectile_allowed.get() == other.f().projectile_allowed.get() && self.f().original_projectile_allowed.get() == other.f().original_projectile_allowed.get();
    }
}
