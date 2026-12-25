// Translated from com.openrsc.server.plugins.MiniGameInterface by tools/translate. Do not edit.

use crate::prelude::*;

interface! { pub MiniGameInterface "com.openrsc.server.plugins.MiniGameInterface" [] }

impl MiniGameInterface {
    pub fn get_mini_game_id(&self) -> i32 {
        match self.find::<fn(&Obj) -> i32>(MINI_GAME_INTERFACE_GET_MINI_GAME_ID) {
            Some(found) => found(self.obj_ref()),
            None => missing("plugins.MiniGameInterface.getMiniGameId()"),
        }
    }
    pub fn get_mini_game_name(&self) -> Str {
        match self.find::<fn(&Obj) -> Str>(MINI_GAME_INTERFACE_GET_MINI_GAME_NAME) {
            Some(found) => found(self.obj_ref()),
            None => missing("plugins.MiniGameInterface.getMiniGameName()"),
        }
    }
    pub fn is_members(&self) -> bool {
        match self.find::<fn(&Obj) -> bool>(MINI_GAME_INTERFACE_IS_MEMBERS) {
            Some(found) => found(self.obj_ref()),
            None => missing("plugins.MiniGameInterface.isMembers()"),
        }
    }
    pub fn handle_reward(&self, player: &Player) {
        match self.find::<fn(&Obj, &Player)>(MINI_GAME_INTERFACE_HANDLE_REWARD) {
            Some(found) => found(self.obj_ref(), player),
            None => missing("plugins.MiniGameInterface.handleReward(com.openrsc.server.model.entity.player.Player)"),
        }
    }
}
