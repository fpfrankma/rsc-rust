// Translated from com.openrsc.server.model.Point by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Point(PointFields): Obj, "com.openrsc.server.model.Point" [] {
        x: i16,
        y: i16,
    }
    methods {
        HASH_CODE: fn(&Obj) -> i32 = |this| Point::of(this).hash_code();
        EQUALS: fn(&Obj, &Object) -> bool = |this, o| Point::of(this).equals(o);
        TO_STRING: fn(&Obj) -> Str = |this| Point::of(this).to_string();
    }
}

impl Point {
    pub const UNABLE_TO_CONVERT: i32 = -10000;
    pub const BAD_COORDINATE_LENGTH: i32 = 0;
    pub const NOT_A_NUMBER: i32 = 1;
    #[allow(non_snake_case)]
    pub fn wildernessLocations() -> &'static Field<List<WildernessLocation>> {
        Self::class_init();
        static_field!(List<WildernessLocation> = List::<WildernessLocation>::new())
    }
    fn class_init() {
        once! {
            Point::wildernessLocations().get().add(&WildernessLocation::new(WildernessLocationWildState::MEMBERS_WILD, 195, 3206, 234, 3258));
            Point::wildernessLocations().get().add(&WildernessLocation::new(WildernessLocationWildState::MEMBERS_WILD, 129, 180, 163, 219));
            Point::wildernessLocations().get().add(&WildernessLocation::new(WildernessLocationWildState::MEMBERS_WILD, 243, 2988, 283, 3020));
        }
    }
    pub fn new(x: i32, y: i32) -> Self {
        let this = Self::create();
        this.init(x, y);
        this
    }
    pub fn init(&self, x: i32, y: i32) {
        self.init_short_short(x as i16, y as i16);
    }
    pub fn new_short_short(x: i16, y: i16) -> Self {
        let this = Self::create();
        this.init_short_short(x, y);
        this
    }
    pub fn init_short_short(&self, x: i16, y: i16) {
        self.f().x.set(x);
        self.f().y.set(y);
    }
    pub fn location(x: i32, y: i32) -> Point {
        return Point::location_short_short(x as i16, y as i16);
    }
    pub fn location_short_short(x: i16, y: i16) -> Point {
        if (x as i32) < 0 || (y as i32) < 0 {
            throw(Throwable::new("IllegalArgumentException", &cat!("Point may not contain non negative values x:", x, " y:", y).obj().text()));
        }
        return Point::new_short_short(x, y);
    }
    pub fn within_range(&self, point: &Point, radius: i32) -> bool {
        return self.get_distance_pythagoras(point) <= radius;
    }
    pub fn within_grid_range(&self, point: &Point, grid_size: i32) -> bool {
        let x_diff: i32 = ((self.f().x.get() as i32) >> 3) - ((point.f().x.get() as i32) >> 3);
        let y_diff: i32 = ((self.f().y.get() as i32) >> 3) - ((point.f().y.get() as i32) >> 3);
        return x_diff <= grid_size && x_diff >= -grid_size && y_diff <= grid_size && y_diff >= -grid_size;
    }
    pub fn get_x(&self) -> i32 {
        return self.f().x.get() as i32;
    }
    pub fn get_y(&self) -> i32 {
        return self.f().y.get() as i32;
    }
    pub fn hash_code(&self) -> i32 {
        return (self.f().x.get() as i32) << 16 | (self.f().y.get() as i32);
    }
    pub fn in_bounds(&self, x1: i32, y1: i32, x2: i32, y2: i32) -> bool {
        return (self.f().x.get() as i32) >= x1 && (self.f().x.get() as i32) <= x2 && (self.f().y.get() as i32) >= y1 && (self.f().y.get() as i32) <= y2;
    }
    pub fn in_hero_quest_range_room(&self) -> bool {
        return self.in_bounds(459, 672, 460, 673);
    }
    pub fn on_tutorial_island(&self) -> bool {
        return self.in_bounds(190, 720, 240, 770);
    }
    pub fn on_black_hole(&self) -> bool {
        return self.in_bounds(303, 3298, 307, 3302);
    }
    pub fn in_tutorial_landing(&self) -> bool {
        return self.in_bounds(214, 739, 221, 747);
    }
    pub fn around_tutorial_rat_zone(&self) -> bool {
        return self.in_bounds(226, 728, 234, 738);
    }
    pub fn in_mod_room(&self) -> bool {
        return self.in_bounds(64, 1639, 80, 1643);
    }
    pub fn in_wilderness(&self) -> bool {
        return self.wilderness_level() > 0;
    }
    pub fn in_varrock(&self) -> bool {
        return self.in_bounds(78, 490, 175, 537) || self.in_bounds(92, 444, 150, 490);
    }
    pub fn in_ardougne(&self) -> bool {
        return self.in_bounds(500, 537, 600, 708);
    }
    pub fn in_brimhaven(&self) -> bool {
        return self.in_bounds(435, 644, 477, 709);
    }
    pub fn in_karamja(&self) -> bool {
        return self.in_bounds(323, 644, 679, 908);
    }
    pub fn is_in_seers_party_hall(&self) -> bool {
        return self.is_in_seers_party_hall_upstairs() || self.is_in_seers_party_hall_downstairs();
    }
    pub fn is_in_seers_party_hall_upstairs(&self) -> bool {
        return self.in_bounds(490, 1408, 500, 1415);
    }
    pub fn is_in_seers_party_hall_downstairs(&self) -> bool {
        return self.in_bounds(490, 464, 500, 471);
    }
    pub fn is_in_fisher_king_realm(&self) -> bool {
        return self.in_bounds(388, 4, 427, 40) || self.in_bounds(484, 4, 523, 40) || self.in_bounds(411, 976, 519, 984) || self.in_bounds(411, 1920, 518, 1925) || self.in_bounds(511, 976, 519, 984) || self.in_bounds(511, 1920, 518, 1925);
    }
    pub fn is_inside_grand_tree_ground(&self) -> bool {
        return self.in_bounds(410, 158, 422, 170);
    }
    pub fn wilderness_level(&self) -> i32 {
        let mut wild: i32 = 2203 - ((self.f().y.get() as i32) + (1776 - 944 * Formulae::get_height_point(self)));
        if (self.f().x.get() as i32) + 2304 >= 2640 {
            wild = -50;
        }
        if wild > 0 {
            return 1 + wild / 6;
        }
        return 0;
    }
    pub fn equals(&self, o: &Object) -> bool {
        if self.obj().same(&o.obj()) {
            return true;
        }
        if !o.is::<Point>() || o.is_null() {
            return false;
        }
        let point: Point = o.cast::<Point>();
        return (self.f().x.get() as i32) == (point.f().x.get() as i32) && (self.f().y.get() as i32) == (point.f().y.get() as i32);
    }
    pub fn to_string(&self) -> Str {
        return cat!("(", self.f().x.get(), ", ", self.f().y.get(), ")");
    }
    pub fn is_within1_tile(&self, o2: &Point) -> bool {
        let x_diff: i32 = i32::abs(self.get_x() - o2.get_x());
        let y_diff: i32 = i32::abs(self.get_y() - o2.get_y());
        return x_diff <= 1 && y_diff <= 1;
    }
    pub fn get_distance_pythagoras(&self, o2: &Point) -> i32 {
        return f64::sqrt(f64::powf((self.get_x() - o2.get_x()) as f64, 2.0) + f64::powf((self.get_y() - o2.get_y()) as f64, 2.0)) as i32;
    }
    pub fn in_dwarf_area(&self) -> bool {
        return self.in_bounds(240, 432, 309, 527);
    }
    pub fn in_platform_area(&self) -> bool {
        return self.in_bounds(492, 614, 498, 620);
    }
    pub fn in_mage_arena(&self) -> bool {
        return self.in_bounds(217, 119, 239, 141);
    }
    pub fn in_mage_arena_log_out_zone(&self) -> bool {
        let bottom: i32 = 141;
        return self.in_bounds(221, 113, 235, bottom) || self.in_bounds(220, 114, 220, bottom) || self.in_bounds(218, 116, 219, bottom) || self.in_bounds(217, 117, 217, bottom) || self.in_bounds(215, 118, 216, bottom) || self.in_bounds(214, 119, 214, bottom) || self.in_bounds(213, 120, 213, bottom) || self.in_bounds(236, 114, 236, bottom) || self.in_bounds(237, 115, 239, bottom) || self.in_bounds(240, 117, 240, bottom) || self.in_bounds(241, 118, 241, bottom) || self.in_bounds(242, 120, 242, bottom) || self.in_bounds(243, 122, 243, bottom) || self.in_bounds(244, 123, 244, bottom) || self.in_bounds(245, 127, 241, 130) || self.in_bounds(245, 137, 241, bottom);
    }
    pub fn in_ibans_chamber_log_out_zone(&self) -> bool {
        return self.in_bounds(794, 3463, 807, 3475);
    }
    pub fn in_tourist_trap_cave(&self) -> bool {
        return self.in_bounds(49, 3600, 95, 3647);
    }
    pub fn is_inside_flame_wall(&self) -> bool {
        return self.in_bounds(450, 3704, 455, 3711);
    }
    pub fn is_around_boulder_rock(&self) -> bool {
        return self.in_bounds(404, 3730, 418, 3744) || self.in_bounds(407, 3718, 421, 3732) || self.in_bounds(417, 3716, 431, 3730);
    }
    pub fn is_around_totem_pole(&self) -> bool {
        return self.in_bounds(360, 881, 374, 895) || self.in_bounds(388, 889, 402, 903) || self.in_bounds(456, 882, 470, 896);
    }
    pub fn is_in_watchtower_pedestal(&self) -> bool {
        return (self.f().x.get() as i32) == 490 && (self.f().y.get() as i32) == 3520 || (self.f().x.get() as i32) == 495 && (self.f().y.get() as i32) == 3520 || (self.f().x.get() as i32) == 490 && (self.f().y.get() as i32) == 3525 || (self.f().x.get() as i32) == 495 && (self.f().y.get() as i32) == 3525;
    }
    pub fn is_in_bank(&self, map_data: i32) -> bool {
        return self.in_bounds(87, 689, 93, 700) && map_data >= 29 || self.in_bounds(437, 491, 443, 496) || self.in_bounds(216, 634, 223, 638) && map_data >= 24 || self.in_bounds(577, 572, 585, 576) || self.in_bounds(551, 609, 554, 616) || self.in_bounds(212, 448, 220, 453) && map_data >= 23 || self.in_bounds(280, 564, 286, 573) && map_data >= 27 || self.in_bounds(328, 549, 334, 557) || self.in_bounds(714, 1399, 718, 1403) || self.in_bounds(508, 2421, 517, 2423) || self.in_bounds(451, 3376, 457, 3380) || self.in_bounds(498, 447, 504, 453) || self.in_bounds(59, 731, 59, 731) || self.in_bounds(399, 848, 404, 854) || self.in_bounds(196, 746, 203, 754) || self.in_bounds(712, 1440, 716, 1464) || self.in_bounds(98, 510, 106, 515) && map_data >= 24 || self.in_bounds(147, 498, 153, 506) || self.in_bounds(585, 750, 590, 758) || self.in_bounds(172, 3521, 176, 3528) || self.in_bounds(172, 3529, 174, 3529) || self.in_bounds(170, 3521, 171, 3525);
    }
    pub fn from_hopper(&self) -> bool {
        return self.obj().equals(&Point::new(166, 599).obj()) || self.obj().equals(&Point::new(179, 481).obj()) || self.obj().equals(&Point::new(565, 532).obj()) || self.obj().equals(&Point::new(162, 3533).obj());
    }
}
