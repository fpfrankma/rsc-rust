// Translated from com.openrsc.server.database.GameDatabase by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub GameDatabase(GameDatabaseFields): Obj, "com.openrsc.server.database.GameDatabase" [] {
        server: Server,
    }
    methods {
    }
}

impl GameDatabase {
    pub fn get_item_id_list(&self) -> Set<Option<i64>> {
        match self.find::<fn(&Obj) -> Set<Option<i64>>>(GAME_DATABASE_GET_ITEM_ID_LIST) {
            Some(found) => found(self.obj_ref()),
            None => missing("database.GameDatabase.getItemIDList()"),
        }
    }
    pub fn start_transaction(&self) {
        match self.find::<fn(&Obj)>(GAME_DATABASE_START_TRANSACTION) {
            Some(found) => found(self.obj_ref()),
            None => missing("database.GameDatabase.startTransaction()"),
        }
    }
    pub fn commit_transaction(&self) {
        match self.find::<fn(&Obj)>(GAME_DATABASE_COMMIT_TRANSACTION) {
            Some(found) => found(self.obj_ref()),
            None => missing("database.GameDatabase.commitTransaction()"),
        }
    }
    pub fn rollback_transaction(&self) {
        match self.find::<fn(&Obj)>(GAME_DATABASE_ROLLBACK_TRANSACTION) {
            Some(found) => found(self.obj_ref()),
            None => missing("database.GameDatabase.rollbackTransaction()"),
        }
    }
    pub fn query_player_exists(&self, player_id: i32) -> bool {
        match self.find::<fn(&Obj, i32) -> bool>(GAME_DATABASE_QUERY_PLAYER_EXISTS) {
            Some(found) => found(self.obj_ref(), player_id),
            None => missing("database.GameDatabase.queryPlayerExists(int)"),
        }
    }
    pub fn query_player_exists_string(&self, username: &Str) -> bool {
        match self.find::<fn(&Obj, &Str) -> bool>(GAME_DATABASE_QUERY_PLAYER_EXISTS_STRING) {
            Some(found) => found(self.obj_ref(), username),
            None => missing("database.GameDatabase.queryPlayerExists(java.lang.String)"),
        }
    }
    pub fn query_get_proper_username_capitalization(&self, username: &Str) -> PlayerFriend {
        match self.find::<fn(&Obj, &Str) -> PlayerFriend>(GAME_DATABASE_QUERY_GET_PROPER_USERNAME_CAPITALIZATION) {
            Some(found) => found(self.obj_ref(), username),
            None => missing("database.GameDatabase.queryGetProperUsernameCapitalization(java.lang.String)"),
        }
    }
    pub fn query_player_id_from_username(&self, username: &Str) -> i32 {
        match self.find::<fn(&Obj, &Str) -> i32>(GAME_DATABASE_QUERY_PLAYER_ID_FROM_USERNAME) {
            Some(found) => found(self.obj_ref(), username),
            None => missing("database.GameDatabase.queryPlayerIdFromUsername(java.lang.String)"),
        }
    }
    pub fn query_rename_player(&self, player_id: i32, old_old_name: &Str, old_name: &Str, new_name: &Str, change_type: i32) {
        match self.find::<fn(&Obj, i32, &Str, &Str, &Str, i32)>(GAME_DATABASE_QUERY_RENAME_PLAYER) {
            Some(found) => found(self.obj_ref(), player_id, old_old_name, old_name, new_name, change_type),
            None => missing("database.GameDatabase.queryRenamePlayer(int,java.lang.String,java.lang.String,java.lang.String,int)"),
        }
    }
    pub fn query_in_use_item_ids(&self) -> Array<Option<i64>> {
        match self.find::<fn(&Obj) -> Array<Option<i64>>>(GAME_DATABASE_QUERY_IN_USE_ITEM_IDS) {
            Some(found) => found(self.obj_ref()),
            None => missing("database.GameDatabase.queryInUseItemIds()"),
        }
    }
    pub fn query_add_drop_log(&self, drop: &ItemDrop) {
        match self.find::<fn(&Obj, &ItemDrop)>(GAME_DATABASE_QUERY_ADD_DROP_LOG) {
            Some(found) => found(self.obj_ref(), drop),
            None => missing("database.GameDatabase.queryAddDropLog(com.openrsc.server.database.struct.ItemDrop)"),
        }
    }
    pub fn query_player_login_data(&self, username: &Str) -> PlayerLoginData {
        match self.find::<fn(&Obj, &Str) -> PlayerLoginData>(GAME_DATABASE_QUERY_PLAYER_LOGIN_DATA) {
            Some(found) => found(self.obj_ref(), username),
            None => missing("database.GameDatabase.queryPlayerLoginData(java.lang.String)"),
        }
    }
    pub fn query_player_login_data_by_former_name(&self, former_username: &Str) -> PlayerLoginData {
        match self.find::<fn(&Obj, &Str) -> PlayerLoginData>(GAME_DATABASE_QUERY_PLAYER_LOGIN_DATA_BY_FORMER_NAME) {
            Some(found) => found(self.obj_ref(), former_username),
            None => missing("database.GameDatabase.queryPlayerLoginDataByFormerName(java.lang.String)"),
        }
    }
    pub fn query_former_name_involuntary_change(&self, attempted_username: &Str) -> InvoluntaryChangeDetails {
        match self.find::<fn(&Obj, &Str) -> InvoluntaryChangeDetails>(GAME_DATABASE_QUERY_FORMER_NAME_INVOLUNTARY_CHANGE) {
            Some(found) => found(self.obj_ref(), attempted_username),
            None => missing("database.GameDatabase.queryFormerNameInvoluntaryChange(java.lang.String)"),
        }
    }
    pub fn query_player_recovery_changes(&self, player: &Player) -> Array<PlayerRecoveryQuestions> {
        match self.find::<fn(&Obj, &Player) -> Array<PlayerRecoveryQuestions>>(GAME_DATABASE_QUERY_PLAYER_RECOVERY_CHANGES) {
            Some(found) => found(self.obj_ref(), player),
            None => missing("database.GameDatabase.queryPlayerRecoveryChanges(com.openrsc.server.model.entity.player.Player)"),
        }
    }
    pub fn query_create_player(&self, username: &Str, email: &Str, password: &Str, creation_date: i64, ip: &Str) {
        match self.find::<fn(&Obj, &Str, &Str, &Str, i64, &Str)>(GAME_DATABASE_QUERY_CREATE_PLAYER) {
            Some(found) => found(self.obj_ref(), username, email, password, creation_date, ip),
            None => missing("database.GameDatabase.queryCreatePlayer(java.lang.String,java.lang.String,java.lang.String,long,java.lang.String)"),
        }
    }
    pub fn query_initialize_max_stats(&self, player_id: i32) {
        match self.find::<fn(&Obj, i32)>(GAME_DATABASE_QUERY_INITIALIZE_MAX_STATS) {
            Some(found) => found(self.obj_ref(), player_id),
            None => missing("database.GameDatabase.queryInitializeMaxStats(int)"),
        }
    }
    pub fn query_initialize_stats(&self, player_id: i32) {
        match self.find::<fn(&Obj, i32)>(GAME_DATABASE_QUERY_INITIALIZE_STATS) {
            Some(found) => found(self.obj_ref(), player_id),
            None => missing("database.GameDatabase.queryInitializeStats(int)"),
        }
    }
    pub fn query_initialize_exp(&self, player_id: i32) {
        match self.find::<fn(&Obj, i32)>(GAME_DATABASE_QUERY_INITIALIZE_EXP) {
            Some(found) => found(self.obj_ref(), player_id),
            None => missing("database.GameDatabase.queryInitializeExp(int)"),
        }
    }
    pub fn query_initialize_exp_capped(&self, player_id: i32) {
        match self.find::<fn(&Obj, i32)>(GAME_DATABASE_QUERY_INITIALIZE_EXP_CAPPED) {
            Some(found) => found(self.obj_ref(), player_id),
            None => missing("database.GameDatabase.queryInitializeExpCapped(int)"),
        }
    }
    pub fn query_load_player_data(&self, player: &Player) -> PlayerData {
        match self.find::<fn(&Obj, &Player) -> PlayerData>(GAME_DATABASE_QUERY_LOAD_PLAYER_DATA) {
            Some(found) => found(self.obj_ref(), player),
            None => missing("database.GameDatabase.queryLoadPlayerData(com.openrsc.server.model.entity.player.Player)"),
        }
    }
    pub fn query_insert_login_attempt(&self, login_log: &LoginLog) -> bool {
        match self.find::<fn(&Obj, &LoginLog) -> bool>(GAME_DATABASE_QUERY_INSERT_LOGIN_ATTEMPT) {
            Some(found) => found(self.obj_ref(), login_log),
            None => missing("database.GameDatabase.queryInsertLoginAttempt(com.openrsc.server.database.impl.mysql.queries.logging.LoginLog)"),
        }
    }
    pub fn query_load_player_inv_items(&self, player_database_id: i32) -> Array<PlayerInventory> {
        match self.find::<fn(&Obj, i32) -> Array<PlayerInventory>>(GAME_DATABASE_QUERY_LOAD_PLAYER_INV_ITEMS) {
            Some(found) => found(self.obj_ref(), player_database_id),
            None => missing("database.GameDatabase.queryLoadPlayerInvItems(int)"),
        }
    }
    pub fn query_load_player_bank_items(&self, player_database_id: i32) -> Array<PlayerBank> {
        match self.find::<fn(&Obj, i32) -> Array<PlayerBank>>(GAME_DATABASE_QUERY_LOAD_PLAYER_BANK_ITEMS) {
            Some(found) => found(self.obj_ref(), player_database_id),
            None => missing("database.GameDatabase.queryLoadPlayerBankItems(int)"),
        }
    }
    pub fn query_load_player_friends(&self, player: &Player) -> Array<PlayerFriend> {
        match self.find::<fn(&Obj, &Player) -> Array<PlayerFriend>>(GAME_DATABASE_QUERY_LOAD_PLAYER_FRIENDS) {
            Some(found) => found(self.obj_ref(), player),
            None => missing("database.GameDatabase.queryLoadPlayerFriends(com.openrsc.server.model.entity.player.Player)"),
        }
    }
    pub fn query_load_player_ignored(&self, player: &Player) -> Array<PlayerIgnore> {
        match self.find::<fn(&Obj, &Player) -> Array<PlayerIgnore>>(GAME_DATABASE_QUERY_LOAD_PLAYER_IGNORED) {
            Some(found) => found(self.obj_ref(), player),
            None => missing("database.GameDatabase.queryLoadPlayerIgnored(com.openrsc.server.model.entity.player.Player)"),
        }
    }
    pub fn query_load_player_quests(&self, player: &Player) -> Array<PlayerQuest> {
        match self.find::<fn(&Obj, &Player) -> Array<PlayerQuest>>(GAME_DATABASE_QUERY_LOAD_PLAYER_QUESTS) {
            Some(found) => found(self.obj_ref(), player),
            None => missing("database.GameDatabase.queryLoadPlayerQuests(com.openrsc.server.model.entity.player.Player)"),
        }
    }
    pub fn query_load_player_cache(&self, player: &Player) -> Array<PlayerCache> {
        match self.find::<fn(&Obj, &Player) -> Array<PlayerCache>>(GAME_DATABASE_QUERY_LOAD_PLAYER_CACHE) {
            Some(found) => found(self.obj_ref(), player),
            None => missing("database.GameDatabase.queryLoadPlayerCache(com.openrsc.server.model.entity.player.Player)"),
        }
    }
    pub fn query_load_player_npc_kills(&self, player: &Player) -> Array<PlayerNpcKills> {
        match self.find::<fn(&Obj, &Player) -> Array<PlayerNpcKills>>(GAME_DATABASE_QUERY_LOAD_PLAYER_NPC_KILLS) {
            Some(found) => found(self.obj_ref(), player),
            None => missing("database.GameDatabase.queryLoadPlayerNpcKills(com.openrsc.server.model.entity.player.Player)"),
        }
    }
    pub fn query_load_player_skills(&self, player: &Player, is_max: bool) -> Array<PlayerSkills> {
        match self.find::<fn(&Obj, &Player, bool) -> Array<PlayerSkills>>(GAME_DATABASE_QUERY_LOAD_PLAYER_SKILLS) {
            Some(found) => found(self.obj_ref(), player, is_max),
            None => missing("database.GameDatabase.queryLoadPlayerSkills(com.openrsc.server.model.entity.player.Player,boolean)"),
        }
    }
    pub fn query_load_player_experience(&self, player_id: i32) -> Array<PlayerExperience> {
        match self.find::<fn(&Obj, i32) -> Array<PlayerExperience>>(GAME_DATABASE_QUERY_LOAD_PLAYER_EXPERIENCE) {
            Some(found) => found(self.obj_ref(), player_id),
            None => missing("database.GameDatabase.queryLoadPlayerExperience(int)"),
        }
    }
    pub fn query_load_player_experience_capped(&self, player_id: i32) -> Array<PlayerExperienceCapped> {
        match self.find::<fn(&Obj, i32) -> Array<PlayerExperienceCapped>>(GAME_DATABASE_QUERY_LOAD_PLAYER_EXPERIENCE_CAPPED) {
            Some(found) => found(self.obj_ref(), player_id),
            None => missing("database.GameDatabase.queryLoadPlayerExperienceCapped(int)"),
        }
    }
    pub fn query_previous_password(&self, player_id: i32) -> Str {
        match self.find::<fn(&Obj, i32) -> Str>(GAME_DATABASE_QUERY_PREVIOUS_PASSWORD) {
            Some(found) => found(self.obj_ref(), player_id),
            None => missing("database.GameDatabase.queryPreviousPassword(int)"),
        }
    }
    pub fn query_player_recovery_data(&self, player_id: i32, table_name: &Str) -> PlayerRecoveryQuestions {
        match self.find::<fn(&Obj, i32, &Str) -> PlayerRecoveryQuestions>(GAME_DATABASE_QUERY_PLAYER_RECOVERY_DATA) {
            Some(found) => found(self.obj_ref(), player_id, table_name),
            None => missing("database.GameDatabase.queryPlayerRecoveryData(int,java.lang.String)"),
        }
    }
    pub fn query_insert_player_recovery_data(&self, player_id: i32, recovery_questions: &PlayerRecoveryQuestions, table_name: &Str) {
        match self.find::<fn(&Obj, i32, &PlayerRecoveryQuestions, &Str)>(GAME_DATABASE_QUERY_INSERT_PLAYER_RECOVERY_DATA) {
            Some(found) => found(self.obj_ref(), player_id, recovery_questions, table_name),
            None => missing("database.GameDatabase.queryInsertPlayerRecoveryData(int,com.openrsc.server.database.struct.PlayerRecoveryQuestions,java.lang.String)"),
        }
    }
    pub fn query_cancel_recovery_change(&self, player_id: i32) {
        match self.find::<fn(&Obj, i32)>(GAME_DATABASE_QUERY_CANCEL_RECOVERY_CHANGE) {
            Some(found) => found(self.obj_ref(), player_id),
            None => missing("database.GameDatabase.queryCancelRecoveryChange(int)"),
        }
    }
    pub fn query_contact_details(&self, player_id: i32) -> PlayerContactDetails {
        match self.find::<fn(&Obj, i32) -> PlayerContactDetails>(GAME_DATABASE_QUERY_CONTACT_DETAILS) {
            Some(found) => found(self.obj_ref(), player_id),
            None => missing("database.GameDatabase.queryContactDetails(int)"),
        }
    }
    pub fn query_insert_contact_details(&self, player_id: i32, contact_details: &PlayerContactDetails) {
        match self.find::<fn(&Obj, i32, &PlayerContactDetails)>(GAME_DATABASE_QUERY_INSERT_CONTACT_DETAILS) {
            Some(found) => found(self.obj_ref(), player_id, contact_details),
            None => missing("database.GameDatabase.queryInsertContactDetails(int,com.openrsc.server.database.struct.PlayerContactDetails)"),
        }
    }
    pub fn query_update_contact_details(&self, player_id: i32, contact_details: &PlayerContactDetails) {
        match self.find::<fn(&Obj, i32, &PlayerContactDetails)>(GAME_DATABASE_QUERY_UPDATE_CONTACT_DETAILS) {
            Some(found) => found(self.obj_ref(), player_id, contact_details),
            None => missing("database.GameDatabase.queryUpdateContactDetails(int,com.openrsc.server.database.struct.PlayerContactDetails)"),
        }
    }
    pub fn query_save_player_data_2(&self, player_id: i32, player_data: &PlayerData) {
        match self.find::<fn(&Obj, i32, &PlayerData)>(GAME_DATABASE_QUERY_SAVE_PLAYER_DATA_2) {
            Some(found) => found(self.obj_ref(), player_id, player_data),
            None => missing("database.GameDatabase.querySavePlayerData(int,com.openrsc.server.database.struct.PlayerData)"),
        }
    }
    pub fn save_player_inventory_2(&self, player_id: i32, inventory: &Array<PlayerInventory>) {
        match self.find::<fn(&Obj, i32, &Array<PlayerInventory>)>(GAME_DATABASE_SAVE_PLAYER_INVENTORY_2) {
            Some(found) => found(self.obj_ref(), player_id, inventory),
            None => missing("database.GameDatabase.savePlayerInventory(int,com.openrsc.server.database.struct.PlayerInventory[])"),
        }
    }
    pub fn save_player_bank_2(&self, player_id: i32, bank: &Array<PlayerBank>) {
        match self.find::<fn(&Obj, i32, &Array<PlayerBank>)>(GAME_DATABASE_SAVE_PLAYER_BANK_2) {
            Some(found) => found(self.obj_ref(), player_id, bank),
            None => missing("database.GameDatabase.savePlayerBank(int,com.openrsc.server.database.struct.PlayerBank[])"),
        }
    }
    pub fn query_save_player_friends_2(&self, player_id: i32, friends: &Array<PlayerFriend>) {
        match self.find::<fn(&Obj, i32, &Array<PlayerFriend>)>(GAME_DATABASE_QUERY_SAVE_PLAYER_FRIENDS_2) {
            Some(found) => found(self.obj_ref(), player_id, friends),
            None => missing("database.GameDatabase.querySavePlayerFriends(int,com.openrsc.server.database.struct.PlayerFriend[])"),
        }
    }
    pub fn query_save_player_ignored_2(&self, player_id: i32, ignore_list: &Array<PlayerIgnore>) {
        match self.find::<fn(&Obj, i32, &Array<PlayerIgnore>)>(GAME_DATABASE_QUERY_SAVE_PLAYER_IGNORED_2) {
            Some(found) => found(self.obj_ref(), player_id, ignore_list),
            None => missing("database.GameDatabase.querySavePlayerIgnored(int,com.openrsc.server.database.struct.PlayerIgnore[])"),
        }
    }
    pub fn query_save_player_quests_2(&self, player_id: i32, quests: &Array<PlayerQuest>) {
        match self.find::<fn(&Obj, i32, &Array<PlayerQuest>)>(GAME_DATABASE_QUERY_SAVE_PLAYER_QUESTS_2) {
            Some(found) => found(self.obj_ref(), player_id, quests),
            None => missing("database.GameDatabase.querySavePlayerQuests(int,com.openrsc.server.database.struct.PlayerQuest[])"),
        }
    }
    pub fn query_save_player_cache_2(&self, player_id: i32, cache: &Array<PlayerCache>) {
        match self.find::<fn(&Obj, i32, &Array<PlayerCache>)>(GAME_DATABASE_QUERY_SAVE_PLAYER_CACHE_2) {
            Some(found) => found(self.obj_ref(), player_id, cache),
            None => missing("database.GameDatabase.querySavePlayerCache(int,com.openrsc.server.database.struct.PlayerCache[])"),
        }
    }
    pub fn query_save_player_npc_kills_2(&self, player_id: i32, kills: &Array<PlayerNpcKills>) {
        match self.find::<fn(&Obj, i32, &Array<PlayerNpcKills>)>(GAME_DATABASE_QUERY_SAVE_PLAYER_NPC_KILLS_2) {
            Some(found) => found(self.obj_ref(), player_id, kills),
            None => missing("database.GameDatabase.querySavePlayerNpcKills(int,com.openrsc.server.database.struct.PlayerNpcKills[])"),
        }
    }
    pub fn query_save_player_max_skills(&self, player_id: i32, max_skill_levels: &Array<PlayerSkills>) {
        match self.find::<fn(&Obj, i32, &Array<PlayerSkills>)>(GAME_DATABASE_QUERY_SAVE_PLAYER_MAX_SKILLS) {
            Some(found) => found(self.obj_ref(), player_id, max_skill_levels),
            None => missing("database.GameDatabase.querySavePlayerMaxSkills(int,com.openrsc.server.database.struct.PlayerSkills[])"),
        }
    }
    pub fn query_save_player_skills_2(&self, player_id: i32, curr_skill_levels: &Array<PlayerSkills>) {
        match self.find::<fn(&Obj, i32, &Array<PlayerSkills>)>(GAME_DATABASE_QUERY_SAVE_PLAYER_SKILLS_2) {
            Some(found) => found(self.obj_ref(), player_id, curr_skill_levels),
            None => missing("database.GameDatabase.querySavePlayerSkills(int,com.openrsc.server.database.struct.PlayerSkills[])"),
        }
    }
    pub fn query_save_player_experience_2(&self, player_id: i32, experience: &Array<PlayerExperience>) {
        match self.find::<fn(&Obj, i32, &Array<PlayerExperience>)>(GAME_DATABASE_QUERY_SAVE_PLAYER_EXPERIENCE_2) {
            Some(found) => found(self.obj_ref(), player_id, experience),
            None => missing("database.GameDatabase.querySavePlayerExperience(int,com.openrsc.server.database.struct.PlayerExperience[])"),
        }
    }
    pub fn query_save_player_max_skill(&self, player_id: i32, skill_id: i32, level: i32) {
        match self.find::<fn(&Obj, i32, i32, i32)>(GAME_DATABASE_QUERY_SAVE_PLAYER_MAX_SKILL) {
            Some(found) => found(self.obj_ref(), player_id, skill_id, level),
            None => missing("database.GameDatabase.querySavePlayerMaxSkill(int,int,int)"),
        }
    }
    pub fn query_save_player_exp_capped(&self, player_id: i32, skill_id: i32, date_capped: i64) {
        match self.find::<fn(&Obj, i32, i32, i64)>(GAME_DATABASE_QUERY_SAVE_PLAYER_EXP_CAPPED) {
            Some(found) => found(self.obj_ref(), player_id, skill_id, date_capped),
            None => missing("database.GameDatabase.querySavePlayerExpCapped(int,int,long)"),
        }
    }
    pub fn query_save_password(&self, player_id: i32, new_password: &Str) {
        match self.find::<fn(&Obj, i32, &Str)>(GAME_DATABASE_QUERY_SAVE_PASSWORD) {
            Some(found) => found(self.obj_ref(), player_id, new_password),
            None => missing("database.GameDatabase.querySavePassword(int,java.lang.String)"),
        }
    }
    pub fn query_save_previous_passwords(&self, player_id: i32, new_last_pass: &Str, new_earlier_pass: &Str) {
        match self.find::<fn(&Obj, i32, &Str, &Str)>(GAME_DATABASE_QUERY_SAVE_PREVIOUS_PASSWORDS) {
            Some(found) => found(self.obj_ref(), player_id, new_last_pass, new_earlier_pass),
            None => missing("database.GameDatabase.querySavePreviousPasswords(int,java.lang.String,java.lang.String)"),
        }
    }
    pub fn query_insert_former_name(&self, player_id: i32, former_name: &Str, who_changed: &Str, change_type: i32, reason: &Str) {
        match self.find::<fn(&Obj, i32, &Str, &Str, i32, &Str)>(GAME_DATABASE_QUERY_INSERT_FORMER_NAME) {
            Some(found) => found(self.obj_ref(), player_id, former_name, who_changed, change_type, reason),
            None => missing("database.GameDatabase.queryInsertFormerName(int,java.lang.String,java.lang.String,int,java.lang.String)"),
        }
    }
    pub fn atomically(&self, runnable: &Runnable) -> bool {
        let result1: Result<Flow<bool>, Throwable> = attempt(|| {
            self.start_transaction();
            runnable.run();
            self.commit_transaction();
            return Flow::Return(true);
            Flow::Next
        });
        match result1 {
            Ok(Flow::Next) => {}
            Ok(Flow::Return(value)) => {
                return value;
            }
            Ok(_) => unreachable!(),
            Err(thrown) => {
                {
                    let ex = thrown;
                    let result2: Result<Flow<bool>, Throwable> = attempt(|| {
                        self.rollback_transaction();
                        Flow::Next
                    });
                    match result2 {
                        Ok(Flow::Next) => {}
                        Ok(_) => unreachable!(),
                        Err(thrown) => {
                            {
                                let rollback_tx_ex = thrown;
                            }
                        }
                    }
                    return false;
                }
            }
        }
        unreachable!()
    }
    pub fn create_player(&self, username: &Str, email: &Str, password: &Str, creation_date: i64, ip: &Str) -> i32 {
        self.query_create_player(username, email, password, creation_date, ip);
        let player_id: i32 = self.query_player_id_from_username(username);
        if player_id != -1 {
            self.query_initialize_max_stats(player_id);
            self.query_initialize_stats(player_id);
            self.query_initialize_exp(player_id);
            self.query_initialize_exp_capped(player_id);
            let skills_size: i32 = self.get_server().get_constants().get_skills().get_skills_count();
            let max_skills: Array<PlayerSkills> = Array::<PlayerSkills>::new(skills_size);
            let skills: Array<PlayerSkills> = Array::<PlayerSkills>::new(skills_size);
            let experiences: Array<PlayerExperience> = Array::<PlayerExperience>::new(skills_size);
            for i in 0..skills_size {
                let max_skill: SkillDef = self.get_server().get_constants().get_skills().get_skill(i);
                max_skills.set(i, PlayerSkills::new());
                max_skills.at(i).f().skill_id.set(i);
                max_skills.at(i).f().skill_level.set(max_skill.get_min_level());
                let skill: SkillDef = self.get_server().get_constants().get_skills().get_skill(i);
                skills.set(i, PlayerSkills::new());
                skills.at(i).f().skill_id.set(i);
                skills.at(i).f().skill_level.set(skill.get_min_level());
                experiences.set(i, PlayerExperience::new());
                experiences.at(i).f().skill_id.set(i);
                if skill.get_min_level() == 1 {
                    experiences.at(i).f().experience.set(0);
                } else {
                    if i == Skill::HITS().get().id().unwrap() {
                        experiences.at(i).f().experience.set(4000);
                    } else {
                        experiences.at(i).f().experience.set(self.get_server().get_constants().get_skills().f().experience_curves.get().get(&skill.get_exp_curve()).at(skill.get_min_level() - 2));
                    }
                }
            }
            self.query_save_player_max_skills(player_id, &max_skills);
            self.query_save_player_skills_2(player_id, &skills);
            self.query_save_player_experience_2(player_id, &experiences);
        }
        return player_id;
    }
    pub fn player_exists(&self, player_id: i32) -> bool {
        return self.query_player_exists(player_id);
    }
    pub fn player_exists_string(&self, username: &Str) -> bool {
        return self.query_player_exists_string(username);
    }
    pub fn get_proper_username_capitalization(&self, username: &Str) -> PlayerFriend {
        return self.query_get_proper_username_capitalization(username);
    }
    pub fn player_id_from_username(&self, username: &Str) -> i32 {
        return self.query_player_id_from_username(username);
    }
    pub fn rename_player(&self, player_id: i32, old_old_name: &Str, old_name: &Str, new_name: &Str, change_type: i32) {
        self.query_rename_player(player_id, old_old_name, old_name, new_name, change_type);
    }
    pub fn get_player_login_data(&self, username: &Str) -> PlayerLoginData {
        return self.query_player_login_data(username);
    }
    pub fn get_player_login_data_by_former_name(&self, former_username: &Str) -> PlayerLoginData {
        return self.query_player_login_data_by_former_name(former_username);
    }
    pub fn get_in_use_item_ids(&self) -> Array<Option<i64>> {
        return self.query_in_use_item_ids();
    }
    pub fn increment_max_item_id(&self, player: &Player) -> i64 {
        return player.get_world().get_server().increment_max_item_id();
    }
    pub fn save_new_password(&self, player_id: i32, new_password: &Str) {
        self.query_save_password(player_id, new_password);
    }
    pub fn save_previous_passwords(&self, player_id: i32, new_last_pass: &Str, new_earlier_pass: &Str) {
        self.query_save_previous_passwords(player_id, new_last_pass, new_earlier_pass);
    }
    pub fn get_previous_password(&self, player_id: i32) -> Str {
        return self.query_previous_password(player_id);
    }
    pub fn get_player_recovery_data(&self, player_id: i32) -> PlayerRecoveryQuestions {
        return self.query_player_recovery_data(player_id, &s("player_recovery"));
    }
    pub fn get_player_change_recovery_data(&self, player_id: i32) -> PlayerRecoveryQuestions {
        return self.query_player_recovery_data(player_id, &s("player_change_recovery"));
    }
    pub fn new_player_recovery_data(&self, player_id: i32, recovery_questions: &PlayerRecoveryQuestions) {
        self.query_insert_player_recovery_data(player_id, recovery_questions, &s("player_recovery"));
    }
    pub fn new_player_change_recovery_data(&self, player_id: i32, recovery_questions: &PlayerRecoveryQuestions) {
        self.query_insert_player_recovery_data(player_id, recovery_questions, &s("player_change_recovery"));
    }
    pub fn cancel_recovery_change_request(&self, player_id: i32) {
        self.query_cancel_recovery_change(player_id);
    }
    pub fn get_contact_details(&self, player_id: i32) -> PlayerContactDetails {
        return self.query_contact_details(player_id);
    }
    pub fn new_contact_details(&self, player_id: i32, contact_details: &PlayerContactDetails) {
        self.query_insert_contact_details(player_id, contact_details);
    }
    pub fn update_contact_details(&self, player_id: i32, contact_details: &PlayerContactDetails) {
        self.query_update_contact_details(player_id, contact_details);
    }
    pub fn add_drop_log(&self, player: &Player, npc: &Npc, drop_id: i32, drop_amount: i32) {
        let drop: ItemDrop = ItemDrop::new();
        drop.f().item_id.set(drop_id);
        drop.f().npc_id.set(npc.get_id());
        drop.f().player_id.set(player.get_database_id());
        drop.f().amount.set(drop_amount);
        self.query_add_drop_log(&drop);
    }
    pub fn get_server(&self) -> Server {
        return self.f().server.get();
    }
    pub fn query_save_player_data(&self, player: &Player) {
        let player_data: PlayerData = PlayerData::new();
        player_data.f().combat_level.set(player.get_combat_level());
        player_data.f().total_level.set(player.get_skills().get_total_level());
        player_data.f().x_location.set(player.get_x());
        player_data.f().y_location.set(player.get_y());
        player_data.f().fatigue.set(player.get_fatigue());
        player_data.f().kills.set(player.get_kills());
        player_data.f().deaths.set(player.get_deaths());
        player_data.f().npc_kills.set(player.get_npc_kills());
        player_data.f().quest_points.set(player.calculate_quest_points());
        player_data.f().hair_colour.set(player.get_settings().get_appearance().get_hair_colour_save() as i32);
        player_data.f().top_colour.set(player.get_settings().get_appearance().get_top_colour_save() as i32);
        player_data.f().trouser_colour.set(player.get_settings().get_appearance().get_trouser_colour_save() as i32);
        player_data.f().skin_colour.set(player.get_settings().get_appearance().get_skin_colour_save() as i32);
        player_data.f().head_sprite.set(player.get_settings().get_appearance().get_head());
        player_data.f().body_sprite.set(player.get_settings().get_appearance().get_body());
        player_data.f().male.set(player.is_male());
        player_data.f().combat_style.set(player.get_combat_style());
        player_data.f().mute_expires.set(player.get_mute_expires());
        player_data.f().group_id.set(player.get_group_id());
        player_data.f().block_chat.set(player.get_settings().get_privacy_setting(PlayerSettings::PRIVACY_BLOCK_CHAT_MESSAGES, false));
        player_data.f().block_private.set(player.get_settings().get_privacy_setting(PlayerSettings::PRIVACY_BLOCK_PRIVATE_MESSAGES, false));
        player_data.f().block_trade.set(player.get_settings().get_privacy_setting(PlayerSettings::PRIVACY_BLOCK_TRADE_REQUESTS, false));
        player_data.f().block_duel.set(player.get_settings().get_privacy_setting(PlayerSettings::PRIVACY_BLOCK_DUEL_REQUESTS, false));
        player_data.f().camera_auto.set(player.get_settings().get_game_setting(PlayerSettings::GAME_SETTING_AUTO_CAMERA));
        player_data.f().one_mouse.set(player.get_settings().get_game_setting(PlayerSettings::GAME_SETTING_MOUSE_BUTTONS));
        player_data.f().sound_off.set(player.get_settings().get_game_setting(PlayerSettings::GAME_SETTING_SOUND_EFFECTS));
        player_data.f().player_id.set(player.get_database_id());
        self.query_save_player_data_2(player.get_database_id(), &player_data);
    }
    pub fn save_player_inventory(&self, player: &Player) {
        let inv_size: i32 = player.get_carried_items().get_inventory().size();
        let inventory: Array<PlayerInventory> = Array::<PlayerInventory>::new(inv_size);
        for i in 0..inv_size {
            inventory.set(i, PlayerInventory::new());
            inventory.at(i).f().item_id.set(player.get_carried_items().get_inventory().get(i).get_item_id());
            inventory.at(i).f().item.set(player.get_carried_items().get_inventory().get(i));
            inventory.at(i).f().wielded.set(player.get_carried_items().get_inventory().get(i).is_wielded());
            inventory.at(i).f().slot.set(i);
            inventory.at(i).f().amount.set(player.get_carried_items().get_inventory().get(i).get_amount());
            inventory.at(i).f().noted.set(player.get_carried_items().get_inventory().get(i).get_noted());
            inventory.at(i).f().catalog_id.set(player.get_carried_items().get_inventory().get(i).get_catalog_id());
            inventory.at(i).f().durability.set(100);
        }
        self.save_player_inventory_2(player.get_database_id(), &inventory);
    }
    pub fn query_save_player_equipped(&self, player: &Player) {
    }
    pub fn save_player_bank(&self, player: &Player) {
        let bank_size: i32 = player.get_bank().size();
        let bank: Array<PlayerBank> = Array::<PlayerBank>::new(bank_size);
        for i in 0..bank_size {
            bank.set(i, PlayerBank::new());
            bank.at(i).f().item_id.set(player.get_bank().get(i).get_item_id());
            bank.at(i).f().item_status.set(player.get_bank().get(i).get_item_status());
        }
        self.save_player_bank_2(player.get_database_id(), &bank);
    }
    pub fn query_save_player_bank_presets(&self, player: &Player) {
        let result1: Result<Flow<()>, Throwable> = attempt(|| {
            Flow::Next
        });
        match result1 {
            Ok(Flow::Next) => {}
            Ok(_) => unreachable!(),
            Err(thrown) => {
                if thrown.is_a("IOException") {
                    let ex = thrown;
                    throw(Throwable::new("GameDatabaseException", &GameDatabase::CLASS.obj().text()));
                } else { throw(thrown) }
            }
        }
    }
    pub fn query_save_player_friends(&self, player: &Player) {
        let list: List<PlayerFriend> = List::<PlayerFriend>::new();
        let entry_set: Set<Entry<Option<i64>, Option<i32>>> = player.get_social().get_friend_list().entry_set();
        for entry in entry_set.each() {
            let friend: PlayerFriend = PlayerFriend::new();
            friend.f().player_hash.set(entry.get_key().unwrap());
            friend.f().player_name.set(player.get_social().get_friend_list_names().get(&Some(friend.f().player_hash.get())));
            friend.f().former_name.set(player.get_social().get_friend_list_former_names().get(&Some(friend.f().player_hash.get())));
            list.add(&friend);
        }
        let friends: Array<PlayerFriend> = list.to_array();
        self.query_save_player_friends_2(player.get_database_id(), &friends);
    }
    pub fn query_save_player_ignored(&self, player: &Player) {
        let ignore_size: i32 = player.get_social().get_ignore_list().size();
        let ignores: Array<PlayerIgnore> = Array::<PlayerIgnore>::new(ignore_size);
        for i in 0..ignore_size {
            ignores.set(i, PlayerIgnore::new());
            ignores.at(i).f().ignored_username_hash.set(player.get_social().get_ignore_list().get(i).unwrap());
            ignores.at(i).f().ignored_former_username_hash.set(player.get_social().get_ignore_list_former_names().get(&Some(ignores.at(i).f().ignored_username_hash.get())).unwrap());
        }
        self.query_save_player_ignored_2(player.get_database_id(), &ignores);
    }
    pub fn query_save_player_quests(&self, player: &Player) {
        let list: List<PlayerQuest> = List::<PlayerQuest>::new();
        let keys: Set<Option<i32>> = player.get_quest_stages().key_set();
        for id in keys.each() {
            let id: i32 = id.unwrap();
            let quest: PlayerQuest = PlayerQuest::new();
            quest.f().quest_id.set(id);
            quest.f().stage.set(player.get_quest_stage(id));
            list.add(&quest);
        }
        let quests: Array<PlayerQuest> = list.to_array();
        self.query_save_player_quests_2(player.get_database_id(), &quests);
    }
    pub fn query_save_player_cache(&self, player: &Player) {
        let cache_size: i32 = player.get_cache().get_cache_map().size();
        let caches: Array<PlayerCache> = Array::<PlayerCache>::new(cache_size);
        let mut i: i32 = 0;
        for key in player.get_cache().get_cache_map().key_set().each() {
            let o: Object = player.get_cache().get_cache_map().get(&key);
            caches.set(i, PlayerCache::new());
            caches.at(i).f().value.set(if !o.is_null() { o.known().text() } else { null() });
            caches.at(i).f().key.set(key.clone());
            if o.is::<Option<i32>>() {
                caches.at(i).f().type_.set(0);
            } else if o.is::<Str>() {
                caches.at(i).f().type_.set(1);
            } else if o.is::<Option<bool>>() {
                caches.at(i).f().type_.set(2);
            } else if o.is::<Option<i64>>() {
                caches.at(i).f().type_.set(3);
            }
            i += 1;
        }
        self.query_save_player_cache_2(player.get_database_id(), &caches);
    }
    pub fn query_save_player_npc_kills(&self, player: &Player) {
        let kills_size: i32 = player.get_kill_cache().size();
        let kill_map: Array<PlayerNpcKills> = Array::<PlayerNpcKills>::new(kills_size);
        let mut i: i32 = 0;
        for e in player.get_kill_cache().entry_set().each() {
            kill_map.set(i, PlayerNpcKills::new());
            kill_map.at(i).f().kill_count.set(e.get_value().unwrap());
            kill_map.at(i).f().npc_id.set(e.get_key().unwrap());
            i += 1;
        }
        self.query_save_player_npc_kills_2(player.get_database_id(), &kill_map);
    }
    pub fn query_save_player_skills(&self, player: &Player) {
        let skills_size: i32 = self.get_server().get_constants().get_skills().get_skills_count();
        let skills: Array<PlayerSkills> = Array::<PlayerSkills>::new(skills_size);
        for i in 0..skills_size {
            skills.set(i, PlayerSkills::new());
            skills.at(i).f().skill_id.set(i);
            skills.at(i).f().skill_level.set(player.get_skills().get_level(i));
        }
        self.query_save_player_skills_2(player.get_database_id(), &skills);
    }
    pub fn query_save_player_experience(&self, player: &Player) {
        let skills_size: i32 = self.get_server().get_constants().get_skills().get_skills_count();
        let skills: Array<PlayerExperience> = Array::<PlayerExperience>::new(skills_size);
        for i in 0..skills_size {
            skills.set(i, PlayerExperience::new());
            skills.at(i).f().skill_id.set(i);
            skills.at(i).f().experience.set(player.get_skills().get_experience(i));
        }
        self.query_save_player_experience_2(player.get_database_id(), &skills);
    }
    pub fn insert_former_name(&self, player_id: i32, former_name: &Str, who_changed: &Str, change_type: i32, reason: &Str) {
        self.query_insert_former_name(player_id, former_name, who_changed, change_type, reason);
    }
}
