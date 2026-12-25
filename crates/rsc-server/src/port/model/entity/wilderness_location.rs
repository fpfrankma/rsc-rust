// Translated from com.openrsc.server.model.entity.WildernessLocation by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub WildernessLocation(WildernessLocationFields): Obj, "com.openrsc.server.model.entity.WildernessLocation" [] {
        wild_state: WildernessLocationWildState,
        min_x: i32,
        min_y: i32,
        max_x: i32,
        max_y: i32,
    }
    methods {
    }
}

impl WildernessLocation {
    pub fn new(wild_state: WildernessLocationWildState, min_x: i32, min_y: i32, max_x: i32, max_y: i32) -> Self {
        let this = Self::create();
        this.init(wild_state, min_x, min_y, max_x, max_y);
        this
    }
    pub fn init(&self, wild_state: WildernessLocationWildState, min_x: i32, min_y: i32, max_x: i32, max_y: i32) {
        self.f().wild_state.set(WildernessLocationWildState::DEFAULT_RULES);
        self.f().wild_state.set(wild_state);
        self.set_min_x(min_x);
        self.set_min_y(min_y);
        self.set_max_x(max_x);
        self.set_max_y(max_y);
    }
    pub fn set_min_x(&self, min_x: i32) {
        self.f().min_x.set(min_x);
    }
    pub fn set_min_y(&self, min_y: i32) {
        self.f().min_y.set(min_y);
    }
    pub fn set_max_x(&self, max_x: i32) {
        self.f().max_x.set(max_x);
    }
    pub fn set_max_y(&self, max_y: i32) {
        self.f().max_y.set(max_y);
    }
}

java_enum! {
    pub WildernessLocationWildState(WildernessLocationWildStateFields) "com.openrsc.server.model.entity.WildernessLocation$WildState" [] {
    }
    constants {
        DEFAULT_RULES = 0 => |it| it.init();
        FREE_WILD = 1 => |it| it.init();
        MEMBERS_WILD = 2 => |it| it.init();
    }
}

impl WildernessLocationWildState {
    pub fn init(&self) {
    }
}
