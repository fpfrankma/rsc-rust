// Translated from com.openrsc.server.constants.Poison by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Poison(PoisonFields): Obj, "com.openrsc.server.constants.Poison" [] {
        npc_data: Map<Option<i32>, Option<i32>>,
        constants: Constants,
    }
    methods {
    }
}

impl Poison {
    pub fn new(constants: &Constants) -> Self {
        let this = Self::create();
        this.init(constants);
        this
    }
    pub fn init(&self, constants: &Constants) {
        self.f().constants.set(constants.clone());
        self.f().npc_data.set({
            let it = Map::<Option<i32>, Option<i32>>::new();
            it.put(&Some(NpcId::POISON_SCORPION.id()), &Some(38));
            it.put(&Some(NpcId::POISON_SPIDER.id()), &Some(68));
            it.put(&Some(NpcId::DUNGEON_SPIDER.id()), &Some(38));
            it.put(&Some(NpcId::TRIBESMAN.id()), &Some(68));
            it.put(&Some(NpcId::JUNGLE_SAVAGE.id()), &Some(68));
            it
        });
    }
}
