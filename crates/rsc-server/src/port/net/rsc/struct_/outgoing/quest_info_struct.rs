// Translated from com.openrsc.server.net.rsc.struct.outgoing.QuestInfoStruct by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub QuestInfoStruct(QuestInfoStructFields): AbstractStruct, "com.openrsc.server.net.rsc.struct.outgoing.QuestInfoStruct" [] {
        quest_completed: Array<i32>,
        is_update: i32,
        number_of_quests: i32,
        quest_id: Array<i32>,
        quest_stage: Array<i32>,
        quest_name: Array<Str>,
    }
    methods {
    }
}

impl QuestInfoStruct {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractStruct::init(self);
    }
}
