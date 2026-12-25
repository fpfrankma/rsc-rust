// Translated from com.openrsc.server.external.NPCLoc by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub NPCLoc(NPCLocFields): Obj, "com.openrsc.server.external.NPCLoc" [] {
        id: i32,
        max_x: i32,
        max_y: i32,
        min_x: i32,
        min_y: i32,
        start_x: i32,
        start_y: i32,
    }
    methods {
    }
}

impl NPCLoc {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn new_7(id: i32, start_x: i32, start_y: i32, min_x: i32, max_x: i32, min_y: i32, max_y: i32) -> Self {
        let this = Self::create();
        this.init_7(id, start_x, start_y, min_x, max_x, min_y, max_y);
        this
    }
    pub fn init_7(&self, id: i32, start_x: i32, start_y: i32, min_x: i32, max_x: i32, min_y: i32, max_y: i32) {
        self.f().id.set(id);
        self.f().start_x.set(start_x);
        self.f().start_y.set(start_y);
        self.f().min_x.set(min_x);
        self.f().max_x.set(max_x);
        self.f().min_y.set(min_y);
        self.f().max_y.set(max_y);
    }
    pub fn get_id(&self) -> i32 {
        return self.f().id.get();
    }
    pub fn max_x(&self) -> i32 {
        return self.f().max_x.get();
    }
    pub fn max_y(&self) -> i32 {
        return self.f().max_y.get();
    }
    pub fn min_x(&self) -> i32 {
        return self.f().min_x.get();
    }
    pub fn min_y(&self) -> i32 {
        return self.f().min_y.get();
    }
    pub fn start_x(&self) -> i32 {
        return self.f().start_x.get();
    }
    pub fn start_y(&self) -> i32 {
        return self.f().start_y.get();
    }
}
