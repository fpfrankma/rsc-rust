// Translated from com.openrsc.server.net.rsc.struct.outgoing.IgnoreListStruct by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub IgnoreListStruct(IgnoreListStructFields): AbstractStruct, "com.openrsc.server.net.rsc.struct.outgoing.IgnoreListStruct" [] {
        list_size: i32,
        name: Array<Str>,
        former_name: Array<Str>,
        update_existing: bool,
    }
    methods {
    }
}

impl IgnoreListStruct {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractStruct::init(self);
    }
}
