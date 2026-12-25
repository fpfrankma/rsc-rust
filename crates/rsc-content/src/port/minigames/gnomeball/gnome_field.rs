// Translated from com.openrsc.server.plugins.authentic.minigames.gnomeball.GnomeField by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub GnomeField(GnomeFieldFields): Obj, "com.openrsc.server.plugins.authentic.minigames.gnomeball.GnomeField" [] {
        gnome_goal: Point,
        low_field: Point,
    }
    methods {
    }
}

impl GnomeField {
    #[allow(non_snake_case)]
    pub fn instance() -> &'static Field<GnomeField> {
        static_field!(GnomeField = null())
    }
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        self.f().gnome_goal.set(Point::new(729, 450));
        self.f().low_field.set(Point::new(742, 450));
    }
    pub fn get_instance() -> GnomeField {
        if GnomeField::instance().get().is_null() {
            GnomeField::instance().set(GnomeField::new());
        }
        return GnomeField::instance().get();
    }
    pub fn resolve_position_to_zone(&self, player: &Player) -> GnomeFieldZone {
        let distance_x_to_goal: i32 = player.get_x() - self.f().gnome_goal.get().get_x();
        let distance_y_to_goal: i32 = player.get_y() - self.f().gnome_goal.get().get_y();
        let skewed_ydist_to_goal: f64 = (distance_y_to_goal as f64) + 0.5;
        let distance_x_to_low_field: i32 = player.get_x() - self.f().low_field.get().get_x();
        if i32::abs(distance_y_to_goal) <= 2 && distance_x_to_goal >= 0 && distance_x_to_goal <= 2 {
            return GnomeFieldZone::ZONE_2XP_INNER;
        } else if f64::abs(skewed_ydist_to_goal) < 4.0 && distance_x_to_goal >= 5 && distance_x_to_goal <= 8 {
            return GnomeFieldZone::ZONE_2XP_OUTER;
        } else if f64::abs(skewed_ydist_to_goal) < 6.0 && distance_x_to_goal >= 1 && distance_x_to_goal <= 4 {
            return GnomeFieldZone::ZONE_1XP_INNER;
        } else if f64::abs(skewed_ydist_to_goal) < 6.0 && distance_x_to_goal >= 9 && distance_x_to_goal <= 12 {
            return GnomeFieldZone::ZONE_1XP_OUTER;
        } else if player.get_x() == self.f().low_field.get().get_x() && distance_y_to_goal >= -5 && distance_y_to_goal <= -1 || player.get_x() > self.f().low_field.get().get_x() && self.discrete_distance(&Point::new(self.f().low_field.get().get_x() + 1, self.f().low_field.get().get_y()), &Point::new(player.get_x(), player.get_y()), true, true) <= 3 {
            return GnomeFieldZone::ZONE_PASS;
        } else if f64::abs(skewed_ydist_to_goal) < 6.0 && distance_x_to_low_field >= 1 && distance_x_to_low_field <= 5 || distance_x_to_low_field == 6 && f64::abs(skewed_ydist_to_goal) < 5.0 {
            return GnomeFieldZone::ZONE_NO_PASS;
        } else if player.get_x() == self.f().low_field.get().get_x() && distance_y_to_goal >= 0 && distance_y_to_goal <= 4 || distance_x_to_low_field >= -2 && distance_x_to_low_field <= -1 && (f64::abs(skewed_ydist_to_goal) as i32) == 6 || f64::abs(skewed_ydist_to_goal) < 5.0 && distance_x_to_goal >= -1 && distance_x_to_low_field <= 0 || distance_x_to_low_field == 2 && f64::abs(skewed_ydist_to_goal) < 4.0 {
            return GnomeFieldZone::ZONE_NOT_VISIBLE;
        } else if player.get_x() >= 720 && player.get_x() <= 743 && (player.get_y() >= 440 && player.get_y() <= 463) {
            return GnomeFieldZone::ZONE_OUTSIDE_THROWABLE;
        }
        return GnomeFieldZone::ZONE_OUTSIDE_KEEP;
    }
    pub fn discrete_distance(&self, base: &Point, point: &Point, skew_x: bool, skew_y: bool) -> i32 {
        let offset_x: f64 = if skew_x { 0.5 } else { 0.0 };
        let offset_y: f64 = if skew_y { 0.5 } else { 0.0 };
        let distance_x: i32 = f64::abs(((point.get_x() - base.get_x()) as f64) + offset_x) as i32;
        let distance_y: i32 = f64::abs(((point.get_y() - base.get_y()) as f64) + offset_y) as i32;
        return distance_x + distance_y;
    }
}

java_enum! {
    pub GnomeFieldZone(GnomeFieldZoneFields) "com.openrsc.server.plugins.authentic.minigames.gnomeball.GnomeField$Zone" [] {
    }
    constants {
        ZONE_1XP_INNER = 0 => |it| it.init();
        ZONE_1XP_OUTER = 1 => |it| it.init();
        ZONE_2XP_INNER = 2 => |it| it.init();
        ZONE_2XP_OUTER = 3 => |it| it.init();
        ZONE_PASS = 4 => |it| it.init();
        ZONE_NO_PASS = 5 => |it| it.init();
        ZONE_NOT_VISIBLE = 6 => |it| it.init();
        ZONE_OUTSIDE_THROWABLE = 7 => |it| it.init();
        ZONE_OUTSIDE_KEEP = 8 => |it| it.init();
    }
}

impl GnomeFieldZone {
    pub fn init(&self) {
    }
}
