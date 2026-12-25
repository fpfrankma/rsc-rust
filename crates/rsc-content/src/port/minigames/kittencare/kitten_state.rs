// Translated from com.openrsc.server.plugins.authentic.minigames.kittencare.KittenState by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub KittenState(KittenStateFields): Obj, "com.openrsc.server.plugins.authentic.minigames.kittencare.KittenState" [] {
        events: i32,
        hunger: i32,
        loneliness: i32,
    }
    methods {
    }
}

impl KittenState {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        self.init_3(0, 0, 0);
    }
    pub fn new_3(events: i32, hunger: i32, loneliness: i32) -> Self {
        let this = Self::create();
        this.init_3(events, hunger, loneliness);
        this
    }
    pub fn init_3(&self, events: i32, hunger: i32, loneliness: i32) {
        self.f().events.set(0);
        self.f().hunger.set(0);
        self.f().loneliness.set(0);
        self.f().events.set(events);
        self.f().hunger.set(hunger);
        self.f().loneliness.set(loneliness);
    }
    pub fn get_events(&self) -> i32 {
        return self.f().events.get();
    }
    pub fn set_events(&self, events: i32) {
        self.f().events.set(events);
    }
    pub fn get_hunger(&self) -> i32 {
        return self.f().hunger.get();
    }
    pub fn set_hunger(&self, hunger: i32) {
        self.f().hunger.set(hunger);
    }
    pub fn get_loneliness(&self) -> i32 {
        return self.f().loneliness.get();
    }
    pub fn set_loneliness(&self, loneliness: i32) {
        self.f().loneliness.set(loneliness);
    }
    pub fn load_state(&self, player: &Player) {
        if player.get_attribute_2(&s("kitten_events"), &Some(-1)).unwrap() == -1 && player.get_cache().has_key(&s("kitten_events")) {
            self.f().events.set(player.get_cache().get_int(&s("kitten_events")));
        } else {
            self.f().events.set(player.get_attribute_2(&s("kitten_events"), &Some(0)).unwrap());
        }
        if player.get_attribute_2(&s("kitten_hunger"), &Some(-1)).unwrap() == -1 && player.get_cache().has_key(&s("kitten_hunger")) {
            self.f().hunger.set(player.get_cache().get_int(&s("kitten_hunger")));
        } else {
            self.f().hunger.set(player.get_attribute_2(&s("kitten_hunger"), &Some(0)).unwrap());
        }
        if player.get_attribute_2(&s("kitten_loneliness"), &Some(-1)).unwrap() == -1 && player.get_cache().has_key(&s("kitten_loneliness")) {
            self.f().loneliness.set(player.get_cache().get_int(&s("kitten_loneliness")));
        } else {
            self.f().loneliness.set(player.get_attribute_2(&s("kitten_loneliness"), &Some(0)).unwrap());
        }
    }
    pub fn save_state(&self, player: &Player) {
        player.set_attribute(&s("kitten_events"), &self.f().events.get().obj());
        player.set_attribute(&s("kitten_hunger"), &self.f().hunger.get().obj());
        player.set_attribute(&s("kitten_loneliness"), &self.f().loneliness.get().obj());
    }
}
