// Translated from com.openrsc.server.net.rsc.struct.incoming.ReportStruct by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub ReportStruct(ReportStructFields): AbstractStruct, "com.openrsc.server.net.rsc.struct.incoming.ReportStruct" [] {
        target_player_name: Str,
        reason: i8,
        suggests_or_mutes: i8,
    }
    methods {
    }
}

impl ReportStruct {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractStruct::init(self);
    }
}
