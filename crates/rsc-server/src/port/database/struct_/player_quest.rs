// Translated from com.openrsc.server.database.struct.PlayerQuest by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub PlayerQuest(PlayerQuestFields): Obj, "com.openrsc.server.database.struct.PlayerQuest" [] {
        quest_id: i32,
        stage: i32,
    }
    methods {
    }
}

impl PlayerQuest {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
}
