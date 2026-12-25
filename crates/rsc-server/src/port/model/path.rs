// Translated from com.openrsc.server.model.Path by tools/translate. Do not edit.

use crate::prelude::*;

java_enum! {
    pub PathPathType(PathPathTypeFields) "com.openrsc.server.model.Path$PathType" [] {
    }
    constants {
        WALK_TO_POINT = 0 => |it| it.init();
        WALK_TO_ENTITY = 1 => |it| it.init();
    }
}

impl PathPathType {
    pub fn init(&self) {
    }
}

class! {
    pub Path(PathFields): Obj, "com.openrsc.server.model.Path" [] {
        waypoints: List<Point>,
        path_type: PathPathType,
        mob: Mob,
    }
    methods {
        TO_STRING: fn(&Obj) -> Str = |this| Path::of(this).to_string();
    }
}

impl Path {
    pub const MAXIMUM_SIZE: i32 = 50;
    pub fn new(mob: &Mob, type_: PathPathType) -> Self {
        let this = Self::create();
        this.init(mob, type_);
        this
    }
    pub fn init(&self, mob: &Mob, type_: PathPathType) {
        self.f().waypoints.set(List::<Point>::new());
        self.set_path_type(type_);
        self.f().mob.set(mob.clone());
    }
    pub fn direction(dx: i32, dy: i32) -> i32 {
        if dx < 0 {
            if dy < 0 {
                return 7;
            } else if dy > 0 {
                return 5;
            } else {
                return 6;
            }
        } else if dx > 0 {
            if dy < 0 {
                return 1;
            } else if dy > 0 {
                return 3;
            } else {
                return 2;
            }
        } else {
            if dy < 0 {
                return 0;
            } else if dy > 0 {
                return 4;
            } else {
                return -1;
            }
        }
        unreachable!()
    }
    pub fn add_step(&self, x: i32, y: i32) {
        if self.f().waypoints.get().size() == 0 {
            self.f().waypoints.get().add(&Point::new(self.f().mob.get().get_x(), self.f().mob.get().get_y()));
        }
        let mut last: Point = self.f().waypoints.get().peek_last();
        let mut diff_x: i32 = x - last.get_x();
        let mut diff_y: i32 = y - last.get_y();
        let mut max_tiles: i32 = 1;
        if self.f().mob.get().is::<Player>() && 1 >= max_tiles {
            let player: Player = self.f().mob.get().cast::<Player>();
            if player.can_logout() && self.f().waypoints.get().size() >= 0 {
                max_tiles = 1;
            }
        }
        while i32::abs(diff_x) > 0 || i32::abs(diff_y) > 0 {
            let move_x: i32 = i32::max(-max_tiles, i32::min(max_tiles, diff_x));
            let move_y: i32 = i32::max(-max_tiles, i32::min(max_tiles, diff_y));
            let can_walk_x: bool = PathValidation::check_adjacent(&self.f().mob.get(), &last, &Point::new(x - (diff_x - move_x), y - diff_y));
            let can_walk_y: bool = PathValidation::check_adjacent(&self.f().mob.get(), &last, &Point::new(x - diff_x, y - (diff_y - move_y)));
            let can_walk_xy: bool = PathValidation::check_adjacent(&self.f().mob.get(), &last, &Point::new(x - (diff_x - move_x), y - (diff_y - move_y)));
            if self.f().mob.get().is::<Player>() && !self.f().mob.get().is_following() && self.f().path_type.get() == PathPathType::WALK_TO_POINT {
                if i32::abs(diff_x) == 1 || i32::abs(diff_y) == 1 {
                    if PathValidation::is_player_blocking(&self.f().mob.get().cast::<Player>(), x, y) {
                        return;
                    }
                }
            }
            if i32::abs(diff_x) > 0 && i32::abs(diff_y) > 0 && can_walk_x && can_walk_y {
                if can_walk_xy {
                    diff_x -= move_x;
                    diff_y -= move_y;
                } else {
                    let can_walk_x2: bool = PathValidation::check_adjacent(&self.f().mob.get(), &Point::new(x - (diff_x - move_x), y - diff_y), &Point::new(x - (diff_x - move_x), y - (diff_y - move_y)));
                    let can_walk_y2: bool = PathValidation::check_adjacent(&self.f().mob.get(), &Point::new(x - diff_x, y - (diff_y - move_y)), &Point::new(x - (diff_x - move_x), y - (diff_y - move_y)));
                    if can_walk_x2 {
                        diff_x -= move_x;
                    } else if can_walk_y2 {
                        diff_y -= move_y;
                    } else {
                        return;
                    }
                }
            } else if i32::abs(diff_x) > 0 && can_walk_x {
                diff_x -= move_x;
            } else if i32::abs(diff_y) > 0 && can_walk_y {
                diff_y -= move_y;
            } else {
                diff_x -= move_x;
                diff_y -= move_y;
            }
            self.add_step_internal(x - diff_x, y - diff_y);
            last = self.f().waypoints.get().peek_last();
        }
    }
    pub fn add_step_internal(&self, x: i32, y: i32) {
        if self.f().waypoints.get().size() >= Path::MAXIMUM_SIZE {
            return;
        }
        let last: Point = self.f().waypoints.get().peek_last();
        let diff_x: i32 = x - last.get_x();
        let diff_y: i32 = y - last.get_y();
        let dir: i32 = Path::direction(diff_x, diff_y);
        if dir > -1 {
            self.f().waypoints.get().add(&Point::new(x, y));
        }
    }
    pub fn add_direct(&self, x: i32, y: i32) {
        if self.f().waypoints.get().size() > Path::MAXIMUM_SIZE {
            return;
        }
        self.f().waypoints.get().add_first(&Point::new(x, y));
    }
    pub fn finish(&self) {
        self.f().waypoints.get().remove_first();
    }
    pub fn is_empty(&self) -> bool {
        return self.f().waypoints.get().is_empty();
    }
    pub fn poll(&self) -> Point {
        return self.f().waypoints.get().poll();
    }
    pub fn get_next_point(&self) -> Point {
        return self.f().waypoints.get().get_first();
    }
    pub fn get_last_point(&self) -> Point {
        return self.f().waypoints.get().get_last();
    }
    pub fn size(&self) -> i32 {
        return self.f().waypoints.get().size();
    }
    pub fn set_path_type(&self, path_type: PathPathType) {
        self.f().path_type.set(path_type);
    }
    pub fn to_string(&self) -> Str {
        return cat!("Path: ", self.f().path_type.get().known().text(), ", ", self.f().waypoints.get().known().text(), "");
    }
}
