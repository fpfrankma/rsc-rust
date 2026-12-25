// Translated from com.openrsc.server.model.world.Area by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Area(AreaFields): Obj, "com.openrsc.server.model.world.Area" [] {
        min_x: i32,
        max_x: i32,
        min_y: i32,
        max_y: i32,
        name: Str,
    }
    methods {
    }
}

impl Area {
    pub fn new(min_x: i32, max_x: i32, min_y: i32, max_y: i32) -> Self {
        let this = Self::create();
        this.init(min_x, max_x, min_y, max_y);
        this
    }
    pub fn init(&self, min_x: i32, max_x: i32, min_y: i32, max_y: i32) {
        self.f().min_x.set(min_x);
        self.f().max_x.set(max_x);
        self.f().min_y.set(min_y);
        self.f().max_y.set(max_y);
    }
    pub fn new_5(min_x: i32, max_x: i32, min_y: i32, max_y: i32, area_name: &Str) -> Self {
        let this = Self::create();
        this.init_5(min_x, max_x, min_y, max_y, area_name);
        this
    }
    pub fn init_5(&self, min_x: i32, max_x: i32, min_y: i32, max_y: i32, area_name: &Str) {
        self.f().min_x.set(min_x);
        self.f().max_x.set(max_x);
        self.f().min_y.set(min_y);
        self.f().max_y.set(max_y);
        self.set_name(area_name);
    }
    pub fn get_min_x(&self) -> i32 {
        return self.f().min_x.get();
    }
    pub fn get_max_x(&self) -> i32 {
        return self.f().max_x.get();
    }
    pub fn get_min_y(&self) -> i32 {
        return self.f().min_y.get();
    }
    pub fn get_max_y(&self) -> i32 {
        return self.f().max_y.get();
    }
    pub fn in_bounds(&self, p: &Point) -> bool {
        let x: i32 = p.get_x();
        let y: i32 = p.get_y();
        return x > self.f().min_x.get() && x < self.f().max_x.get() && y > self.f().min_y.get() && y < self.f().max_y.get();
    }
    pub fn get_name(&self) -> Str {
        return self.f().name.get();
    }
    pub fn set_name(&self, area_name: &Str) {
        self.f().name.set(area_name.clone());
    }
}
