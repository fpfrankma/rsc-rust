// Translated from com.openrsc.server.model.Cache by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Cache(CacheFields): Obj, "com.openrsc.server.model.Cache" [] {
        storage: Map<Str, Object>,
    }
    methods {
    }
}

impl Cache {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        self.f().storage.set(Map::<Str, Object>::new());
    }
    pub fn get_cache_map(&self) -> Map<Str, Object> {
        return self.f().storage.get();
    }
    pub fn has_key(&self, key: &Str) -> bool {
        return self.f().storage.get().contains_key(key);
    }
    pub fn set(&self, key: &Str, i: i32) {
        self.f().storage.get().put(key, &i.obj());
    }
    pub fn store_string_string(&self, key: &Str, s_: &Str) {
        self.f().storage.get().put(key, &s_.obj());
    }
    pub fn store(&self, key: &Str, b: Option<bool>) {
        self.f().storage.get().put(key, &b.obj());
    }
    pub fn store_string_long(&self, key: &Str, l: i64) {
        self.f().storage.get().put(key, &l.obj());
    }
    pub fn get_int(&self, key: &Str) -> i32 {
        if !self.f().storage.get().contains_key(key) {
            throw(Throwable::new("NoSuchElementException", &cat!("No object found for that key: ", key).obj().text()));
        }
        let mut value: Object = self.f().storage.get().get(key);
        if value.is::<Str>() {
            value = Integer::parse_int(&value.cast::<Str>()).obj();
        }
        if !value.is::<Option<i32>>() {
            throw(Throwable::new("IllegalArgumentException", &cat!("Object found, but not an Integer: ", key).obj().text()));
        }
        return value.cast::<Option<i32>>().unwrap();
    }
    pub fn get_string(&self, key: &Str) -> Str {
        if !self.f().storage.get().contains_key(key) {
            throw(Throwable::new("NoSuchElementException", &cat!("No object found for that key: ", key).obj().text()));
        }
        if !self.f().storage.get().get(key).is::<Str>() {
            throw(Throwable::new("IllegalArgumentException", &cat!("Object found, but not an String: ", key).obj().text()));
        }
        return self.f().storage.get().get(key).cast::<Str>();
    }
    pub fn get_boolean(&self, key: &Str) -> Option<bool> {
        if !self.f().storage.get().contains_key(key) {
            throw(Throwable::new("NoSuchElementException", &cat!("No object found for that key: ", key).obj().text()));
        }
        if !self.f().storage.get().get(key).is::<Option<bool>>() {
            throw(Throwable::new("IllegalArgumentException", &cat!("Object found, but not a Boolean: ", key).obj().text()));
        }
        return self.f().storage.get().get(key).cast::<Option<bool>>();
    }
    pub fn get_long(&self, key: &Str) -> i64 {
        if !self.f().storage.get().contains_key(key) {
            throw(Throwable::new("NoSuchElementException", &cat!("No object found for that key: ", key).obj().text()));
        }
        let value: Object = self.f().storage.get().get(key);
        if !value.is::<Option<i64>>() {
            throw(Throwable::new("IllegalArgumentException", &cat!("Object found, but not a Long: ", key).obj().text()));
        }
        return value.cast::<Option<i64>>().unwrap();
    }
    pub fn remove(&self, key: &Str) {
        self.f().storage.get().remove(key);
    }
    pub fn remove_strings(&self, key: &Array<Str>) {
        for s_ in key.each() {
            if self.f().storage.get().contains_key(&s_) {
                self.f().storage.get().remove(&s_);
            }
        }
    }
    pub fn put(&self, key: &Str, o: &Object) {
        self.f().storage.get().put(key, o);
    }
}
