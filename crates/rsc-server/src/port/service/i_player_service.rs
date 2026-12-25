// Translated from com.openrsc.server.service.IPlayerService by tools/translate. Do not edit.

use crate::prelude::*;

interface! { pub IPlayerService "com.openrsc.server.service.IPlayerService" [] }

impl IPlayerService {
    pub fn load_player(&self, rq: &LoginRequest) -> Player {
        match self.find::<fn(&Obj, &LoginRequest) -> Player>(I_PLAYER_SERVICE_LOAD_PLAYER) {
            Some(found) => found(self.obj_ref(), rq),
            None => missing("service.IPlayerService.loadPlayer(com.openrsc.server.login.LoginRequest)"),
        }
    }
    pub fn save_player(&self, player: &Player) -> bool {
        match self.find::<fn(&Obj, &Player) -> bool>(I_PLAYER_SERVICE_SAVE_PLAYER) {
            Some(found) => found(self.obj_ref(), player),
            None => missing("service.IPlayerService.savePlayer(com.openrsc.server.model.entity.player.Player)"),
        }
    }
    pub fn save_player_max_skill(&self, player_id: i32, skill_id: i32, level: i32) {
        match self.find::<fn(&Obj, i32, i32, i32)>(I_PLAYER_SERVICE_SAVE_PLAYER_MAX_SKILL) {
            Some(found) => found(self.obj_ref(), player_id, skill_id, level),
            None => missing("service.IPlayerService.savePlayerMaxSkill(int,int,int)"),
        }
    }
    pub fn save_player_exp_capped(&self, player_id: i32, skill_id: i32, date_capped: i64) {
        match self.find::<fn(&Obj, i32, i32, i64)>(I_PLAYER_SERVICE_SAVE_PLAYER_EXP_CAPPED) {
            Some(found) => found(self.obj_ref(), player_id, skill_id, date_capped),
            None => missing("service.IPlayerService.savePlayerExpCapped(int,int,long)"),
        }
    }
    pub fn save_player_cache(&self, player: &Player) {
        match self.find::<fn(&Obj, &Player)>(I_PLAYER_SERVICE_SAVE_PLAYER_CACHE) {
            Some(found) => found(self.obj_ref(), player),
            None => missing("service.IPlayerService.savePlayerCache(com.openrsc.server.model.entity.player.Player)"),
        }
    }
}
