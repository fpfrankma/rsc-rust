// Translated from com.openrsc.server.net.rsc.struct.incoming.KnownPlayersStruct by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub KnownPlayersStruct(KnownPlayersStructFields): AbstractStruct, "com.openrsc.server.net.rsc.struct.incoming.KnownPlayersStruct" [] {
        player_count: i32,
        player_server_index: Array<i32>,
        player_server_appearance_id: Array<i32>,
    }
    methods {
    }
}

impl KnownPlayersStruct {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractStruct::init(self);
    }
}
