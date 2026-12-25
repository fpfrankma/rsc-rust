// Translated from com.openrsc.server.plugins.shared.model.QuestReward by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub QuestReward(QuestRewardFields): Obj, "com.openrsc.server.plugins.shared.model.QuestReward" [] {
        quest_points: i32,
        xp_rewards: Array<XPReward>,
    }
    methods {
    }
}

impl QuestReward {
    #[allow(non_snake_case)]
    pub fn NONE() -> &'static Field<QuestReward> {
        static_field!(QuestReward = QuestReward::new(0, &Array::<XPReward>::new(0)))
    }
    pub fn new(quest_points: i32, xp_rewards: &Array<XPReward>) -> Self {
        let this = Self::create();
        this.init(quest_points, xp_rewards);
        this
    }
    pub fn init(&self, quest_points: i32, xp_rewards: &Array<XPReward>) {
        self.f().quest_points.set(quest_points);
        self.f().xp_rewards.set(xp_rewards.copy());
    }
    pub fn get_quest_points(&self) -> i32 {
        return self.f().quest_points.get();
    }
    pub fn get_xp_rewards(&self) -> Array<XPReward> {
        return self.f().xp_rewards.get();
    }
}
