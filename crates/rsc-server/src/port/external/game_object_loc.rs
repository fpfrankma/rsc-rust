// Translated from com.openrsc.server.external.GameObjectLoc by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub GameObjectLoc(GameObjectLocFields): Obj, "com.openrsc.server.external.GameObjectLoc" [] {
        direction: i32,
        id: i32,
        perm_id: i32,
        type_: i32,
        location: Point,
        owner: Str,
    }
    methods {
    }
}

impl GameObjectLoc {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        self.f().owner.set(null());
    }
    pub fn new_int_int_int_int_int(id: i32, x: i32, y: i32, direction: i32, type_: i32) -> Self {
        let this = Self::create();
        this.init_int_int_int_int_int(id, x, y, direction, type_);
        this
    }
    pub fn init_int_int_int_int_int(&self, id: i32, x: i32, y: i32, direction: i32, type_: i32) {
        self.init_int_int_int_int_int_string(id, x, y, direction, type_, &null());
    }
    pub fn new_int_int_int_int_int_int(id: i32, perm_id: i32, x: i32, y: i32, direction: i32, type_: i32) -> Self {
        let this = Self::create();
        this.init_int_int_int_int_int_int(id, perm_id, x, y, direction, type_);
        this
    }
    pub fn init_int_int_int_int_int_int(&self, id: i32, perm_id: i32, x: i32, y: i32, direction: i32, type_: i32) {
        self.init_int_int_point_int_int_string(id, perm_id, &Point::new(x, y), direction, type_, &null());
    }
    pub fn new_int_int_int_int_int_string(id: i32, x: i32, y: i32, direction: i32, type_: i32, owner: &Str) -> Self {
        let this = Self::create();
        this.init_int_int_int_int_int_string(id, x, y, direction, type_, owner);
        this
    }
    pub fn init_int_int_int_int_int_string(&self, id: i32, x: i32, y: i32, direction: i32, type_: i32, owner: &Str) {
        self.init_int_point_int_int_string(id, &Point::new(x, y), direction, type_, owner);
    }
    pub fn new_int_point_int_int_string(id: i32, location: &Point, direction: i32, type_: i32, owner: &Str) -> Self {
        let this = Self::create();
        this.init_int_point_int_int_string(id, location, direction, type_, owner);
        this
    }
    pub fn init_int_point_int_int_string(&self, id: i32, location: &Point, direction: i32, type_: i32, owner: &Str) {
        self.init_int_int_point_int_int_string(id, id, location, direction, type_, owner);
    }
    pub fn new_int_int_point_int_int_string(id: i32, perm_id: i32, location: &Point, direction: i32, type_: i32, owner: &Str) -> Self {
        let this = Self::create();
        this.init_int_int_point_int_int_string(id, perm_id, location, direction, type_, owner);
        this
    }
    pub fn init_int_int_point_int_int_string(&self, id: i32, perm_id: i32, location: &Point, direction: i32, type_: i32, owner: &Str) {
        self.f().owner.set(null());
        self.f().id.set(id);
        self.f().perm_id.set(perm_id);
        self.f().location.set(location.clone());
        self.f().direction.set(direction);
        self.f().type_.set(type_);
        self.f().owner.set(owner.clone());
    }
    pub fn get_owner(&self) -> Str {
        return self.f().owner.get();
    }
    pub fn get_direction(&self) -> i32 {
        return self.f().direction.get();
    }
    pub fn get_id(&self) -> i32 {
        return self.f().id.get();
    }
    pub fn get_type(&self) -> i32 {
        return self.f().type_.get();
    }
    pub fn get_location(&self) -> Point {
        return self.f().location.get();
    }
    pub fn get_x(&self) -> i32 {
        return self.f().location.get().get_x();
    }
    pub fn get_y(&self) -> i32 {
        return self.f().location.get().get_y();
    }
}
