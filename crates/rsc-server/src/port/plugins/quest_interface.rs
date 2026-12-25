// Translated from com.openrsc.server.plugins.QuestInterface by tools/translate. Do not edit.

use crate::prelude::*;

interface! { pub QuestInterface "com.openrsc.server.plugins.QuestInterface" [] }

impl QuestInterface {
    pub fn get_quest_id(&self) -> i32 {
        match self.find::<fn(&Obj) -> i32>(QUEST_INTERFACE_GET_QUEST_ID) {
            Some(found) => found(self.obj_ref()),
            None => missing("plugins.QuestInterface.getQuestId()"),
        }
    }
    pub fn get_quest_name(&self) -> Str {
        match self.find::<fn(&Obj) -> Str>(QUEST_INTERFACE_GET_QUEST_NAME) {
            Some(found) => found(self.obj_ref()),
            None => missing("plugins.QuestInterface.getQuestName()"),
        }
    }
    pub fn get_quest_points(&self) -> i32 {
        match self.find::<fn(&Obj) -> i32>(QUEST_INTERFACE_GET_QUEST_POINTS) {
            Some(found) => found(self.obj_ref()),
            None => missing("plugins.QuestInterface.getQuestPoints()"),
        }
    }
    pub fn is_members(&self) -> bool {
        match self.find::<fn(&Obj) -> bool>(QUEST_INTERFACE_IS_MEMBERS) {
            Some(found) => found(self.obj_ref()),
            None => missing("plugins.QuestInterface.isMembers()"),
        }
    }
    pub fn handle_reward<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        match self.find::<for<'b> fn(&'b Obj, &'b Player) -> Later<'b, ()>>(QUEST_INTERFACE_HANDLE_REWARD) {
            Some(found) => found(self.obj_ref(), player),
            None => missing("plugins.QuestInterface.handleReward(com.openrsc.server.model.entity.player.Player)"),
        }
    }
}
