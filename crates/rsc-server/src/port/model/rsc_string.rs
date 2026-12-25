// Translated from com.openrsc.server.model.RSCString by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub RSCString(RSCStringFields): Obj, "com.openrsc.server.model.RSCString" [] {
        s_: Str,
    }
    methods {
        TO_STRING: fn(&Obj) -> Str = |this| RSCString::of(this).to_string();
    }
}

impl RSCString {
    pub fn new(s_: &Str) -> Self {
        let this = Self::create();
        this.init(s_);
        this
    }
    pub fn init(&self, s_: &Str) {
        self.set_internal_string(s_);
    }
    pub fn set_internal_string(&self, s_: &Str) {
        self.f().s_.set(s_.clone());
    }
    pub fn to_string(&self) -> Str {
        return self.f().s_.get();
    }
}
