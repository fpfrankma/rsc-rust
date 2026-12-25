// Translated from com.openrsc.server.model.Skills by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub ModelSkills(ModelSkillsFields): Obj, "com.openrsc.server.model.Skills" [] {
        mob: Mob,
        world: World,
        levels: Array<i32>,
        exps: Array<i32>,
        max_stats: Array<i32>,
        max_stats_mob: Array<i32>,
        exp_caps: Array<i64>,
    }
    methods {
    }
}

impl ModelSkills {
    pub fn new(world: &World, mob: &Mob) -> Self {
        let this = Self::create();
        this.init(world, mob);
        this
    }
    pub fn init(&self, world: &World, mob: &Mob) {
        self.f().mob.set(mob.clone());
        self.f().world.set(world.clone());
        self.f().levels.set(Array::<i32>::new(self.get_world().get_server().get_constants().get_skills().get_skills_count()));
        self.f().exps.set(Array::<i32>::new(self.get_world().get_server().get_constants().get_skills().get_skills_count()));
        self.f().max_stats.set(Array::<i32>::new(self.get_world().get_server().get_constants().get_skills().get_skills_count()));
        self.f().max_stats_mob.set(Array::<i32>::new(self.get_world().get_server().get_constants().get_skills().get_skills_count()));
        self.f().exp_caps.set(Array::<i64>::new(self.get_world().get_server().get_constants().get_skills().get_skills_count()));
        {
            let mut i: i32 = 0;
            while i < self.get_world().get_server().get_constants().get_skills().get_skills_count() {
                let skill: SkillDef = self.get_world().get_server().get_constants().get_skills().get_skill(i);
                self.f().max_stats.get().set(i, { let given: i32 = skill.get_min_level(); self.f().levels.get().set(i, given.clone()); given });
                if skill.get_min_level() == 1 {
                    self.f().exps.get().set(i, 0);
                } else {
                    self.f().exps.get().set(i, self.get_world().get_server().get_constants().get_skills().f().experience_curves.get().get(&skill.get_exp_curve()).at(skill.get_min_level() - 2));
                }
                i += 1;
            }
        }
    }
    pub fn get_level_for_experience(&self, experience: i32) -> i32 {
        return self.get_level_for_experience_2(experience, 1);
    }
    pub fn get_level_for_experience_2(&self, experience: i32, start: i32) -> i32 {
        return self.get_level_for_experience_3(experience, start, 99);
    }
    pub fn get_level_for_experience_3(&self, experience: i32, start: i32, limit: i32) -> i32 {
        {
            let mut level: i32 = start - 1;
            while level < limit - 1 {
                'step1: {
                    if experience < 0 && self.get_world().get_server().get_constants().get_skills().f().experience_curves.get().get(&SkillDefEXPCURVE::ORIGINAL).at(level) >= 0 {
                        break 'step1;
                    }
                    if experience >= self.get_world().get_server().get_constants().get_skills().f().experience_curves.get().get(&SkillDefEXPCURVE::ORIGINAL).at(level) {
                        break 'step1;
                    }
                    return level + 1;
                }
                level += 1;
            }
        }
        return limit;
    }
    pub fn experience_for_level(&self, level: i32) -> i32 {
        let lvl_array_index: i32 = level - 2;
        if lvl_array_index == -1 {
            return 0;
        }
        if lvl_array_index < 0 || lvl_array_index > self.get_world().get_server().get_constants().get_skills().f().experience_curves.get().get(&SkillDefEXPCURVE::ORIGINAL).len() {
            return 0;
        }
        return self.get_world().get_server().get_constants().get_skills().f().experience_curves.get().get(&SkillDefEXPCURVE::ORIGINAL).at(lvl_array_index);
    }
    pub fn get_total_level(&self) -> i32 {
        let mut total: i32 = 0;
        {
            let mut i: i32 = 0;
            while i < self.f().levels.get().len() {
                total += self.get_max_stat(i);
                i += 1;
            }
        }
        return total;
    }
    pub fn get_combat_level(&self, mob: &Mob, is_special: bool) -> i32 {
        return Formulae::get_combatlevel(mob, &self.get_max_stats(), is_special);
    }
    pub fn set_level_4(&self, skill: i32, level: i32, send_update: bool, from_restore_event: bool) {
        self.f().levels.get().set(skill, level);
        if self.f().levels.get().at(skill) <= 0 {
            self.f().levels.get().set(skill, 0);
        }
        if send_update {
            self.send_update(skill);
        }
        if skill != Skill::PRAYER().get().id().unwrap() && skill != Skill::HITS().get().id().unwrap() && !from_restore_event {
            self.f().mob.get().try_resync_stat_event();
        } else if skill == Skill::PRAYER().get().id().unwrap() && self.f().mob.get().is_player() {
            self.f().mob.get().cast::<Player>().set_prayer_state_points(level * 120);
        }
    }
    pub fn set_level_3(&self, skill: i32, level: i32, send_update: bool) {
        self.set_level_4(skill, level, send_update, false);
    }
    pub fn set_level(&self, skill: i32, level: i32) {
        self.set_level_3(skill, level, true);
    }
    pub fn set_experience(&self, skill: i32, exp: i32) {
        let old_lvl: i32 = self.get_max_stat(skill);
        self.f().exps.get().set(skill, exp);
        let new_lvl: i32 = self.get_level_for_experience(self.f().exps.get().at(skill));
        let level_diff: i32 = new_lvl - old_lvl;
        if old_lvl != new_lvl {
            self.f().levels.get().add(skill, level_diff);
            self.f().max_stats.get().add(skill, level_diff);
            self.get_mob().get_update_flags().set_appearance_changed(true);
            if self.get_mob().is_player() {
                let player: Player = self.get_mob().cast::<Player>();
                let result1: Result<Flow<()>, Throwable> = attempt(|| {
                    self.get_world().get_server().get_player_service().save_player_max_skill(player.get_database_id(), skill, self.f().max_stats.get().at(skill));
                    Flow::Next
                });
                match result1 {
                    Ok(Flow::Next) => {}
                    Ok(_) => unreachable!(),
                    Err(thrown) => {
                        if thrown.is_a("GameDatabaseException") {
                            let e = thrown;
                        } else { throw(thrown) }
                    }
                }
            }
        }
        self.send_update(skill);
    }
    pub fn decrement_level(&self, skill: i32) {
        self.f().levels.get().sub(skill, 1);
        if self.f().levels.get().at(skill) <= 0 {
            self.f().levels.get().set(skill, 0);
        }
        self.send_update(skill);
    }
    pub fn subtract_level(&self, skill: i32, amount: i32) {
        self.subtract_level_3(skill, amount, true);
    }
    pub fn subtract_level_3(&self, skill: i32, amount: i32, update: bool) {
        self.f().levels.get().set(skill, self.f().levels.get().at(skill) - amount);
        if self.f().levels.get().at(skill) <= 0 {
            self.f().levels.get().set(skill, 0);
        }
        if update {
            self.send_update(skill);
        }
    }
    pub fn get_level(&self, skill: i32) -> i32 {
        return self.f().levels.get().at(skill);
    }
    pub fn get_experience(&self, skill: i32) -> i32 {
        return self.f().exps.get().at(skill);
    }
    pub fn add_experience(&self, skill: i32, exp: i32) {
        let old_level: i32 = self.get_max_stat(skill);
        let old_exp: i32 = self.f().exps.get().at(skill);
        self.f().exps.get().add(skill, exp);
        let completed_cycle: bool = old_exp < 0 && self.f().exps.get().at(skill) >= 0;
        let achieved_max: bool = Integer::compare_unsigned(self.f().exps.get().at(skill), -1) >= 0;
        if completed_cycle || achieved_max {
            if self.f().exp_caps.get().at(skill) == 0 && self.get_mob().is_player() {
                self.f().exp_caps.get().set(skill, System::current_time_millis() / 1000);
                let result1: Result<Flow<()>, Throwable> = attempt(|| {
                    self.get_world().get_server().get_player_service().save_player_exp_capped(self.get_mob().cast::<Player>().get_database_id(), skill, self.f().exp_caps.get().at(skill));
                    Flow::Next
                });
                match result1 {
                    Ok(Flow::Next) => {}
                    Ok(_) => unreachable!(),
                    Err(thrown) => {
                        if thrown.is_a("GameDatabaseException") {
                            let e = thrown;
                        } else { throw(thrown) }
                    }
                }
            }
        }
        let mut new_level: i32 = old_level;
        if old_level < 99 {
            new_level = self.get_level_for_experience_2(self.f().exps.get().at(skill), old_level);
        }
        let level_diff: i32 = new_level - old_level;
        if self.get_mob().is_player() {
            let player: Player = self.get_mob().cast::<Player>();
            self.send_experience(skill);
        }
        if level_diff > 0 {
            self.f().levels.get().add(skill, level_diff);
            self.f().max_stats.get().add(skill, level_diff);
            if self.get_mob().is_player() {
                let player: Player = self.get_mob().cast::<Player>();
                let result2: Result<Flow<()>, Throwable> = attempt(|| {
                    self.get_world().get_server().get_player_service().save_player_max_skill(player.get_database_id(), skill, self.f().max_stats.get().at(skill));
                    Flow::Next
                });
                match result2 {
                    Ok(Flow::Next) => {}
                    Ok(_) => unreachable!(),
                    Err(thrown) => {
                        if thrown.is_a("GameDatabaseException") {
                            let e = thrown;
                        } else { throw(thrown) }
                    }
                }
                let mut skill_name: Str = null();
                if skill == Skill::DEFENSE().get().id().unwrap() {
                    skill_name = s("defence");
                } else if skill == Skill::HITS().get().id().unwrap() {
                    skill_name = s("hitpoints");
                } else {
                    skill_name = self.get_world().get_server().get_constants().get_skills().get_skill(skill).get_long_name().to_lower_case();
                }
                {
                    if new_level >= 99 - (if self.get_world().get_server().get_config().f().skilling_exp_rate.get() > 1.0 { 9 } else { 19 }) && new_level <= 99 - 1 {
                    } else if new_level == 99 {
                    }
                    ActionSender::send_sound(&self.get_mob().cast::<Player>(), &s("advance"));
                    player.message(&cat!("@gre@You just advanced ", level_diff, " ", skill_name, " level!"));
                    let just_gained_ability_to_global_chat: bool = player.get_total_level() >= 0 && player.get_total_level() - level_diff < 0 && !player.is_muted() && !player.is_global_muted();
                    if just_gained_ability_to_global_chat {
                        player.get_social().message_player_they_just_became_eligible_for_global_chat(&player);
                    }
                }
                self.send_update(skill);
            }
            self.get_mob().get_update_flags().set_appearance_changed(true);
        }
    }
    pub fn send_update(&self, skill: i32) {
        if self.get_mob().is_player() {
            let player: Player = self.get_mob().cast::<Player>();
            if player.get_client_limitations().f().supports_skill_update.get() {
                ActionSender::send_stat(&player, skill);
            } else {
                ActionSender::send_stats(&player);
            }
        }
    }
    pub fn send_experience(&self, skill: i32) {
        if self.get_mob().is_player() {
            let player: Player = self.get_mob().cast::<Player>();
            ActionSender::send_experience(&player, skill);
        }
    }
    pub fn send_update_all(&self) {
        if self.get_mob().is_player() {
            ActionSender::send_stats(&self.get_mob().cast::<Player>());
        }
    }
    pub fn get_max_stats(&self) -> Array<i32> {
        let max_stats: Array<i32> = Array::<i32>::new(self.get_world().get_server().get_constants().get_skills().get_skills_count());
        {
            let mut skill: i32 = 0;
            while skill < max_stats.len() {
                max_stats.set(skill, self.get_max_stat(skill));
                skill += 1;
            }
        }
        return max_stats.clone();
    }
    pub fn get_max_stat(&self, skill: i32) -> i32 {
        if self.get_mob().is::<Player>() {
            return self.f().max_stats.get().at(skill);
        } else {
            return self.f().max_stats_mob.get().at(skill);
        }
        unreachable!()
    }
    pub fn normalize_2(&self, skill: i32, send_update: bool) {
        self.f().levels.get().set(skill, self.get_max_stat(skill));
        if send_update {
            self.send_update(skill);
        }
        if skill == Skill::PRAYER().get().id().unwrap() && self.f().mob.get().is_player() {
            self.get_mob().cast::<Player>().set_prayer_state_points(self.f().levels.get().at(skill) * 120);
        }
    }
    pub fn normalize(&self) {
        self.normalize_1(true);
    }
    pub fn normalize_1(&self, send_update: bool) {
        {
            let mut i: i32 = 0;
            while i < self.get_world().get_server().get_constants().get_skills().get_skills_count() {
                self.normalize_2(i, false);
                i += 1;
            }
        }
        if send_update {
            self.send_update_all();
        }
    }
    pub fn set_level_to(&self, skill: i32, level: i32) {
        if self.get_mob().is::<Player>() {
            self.f().exps.get().set(skill, self.experience_for_level(level));
            self.f().max_stats.get().set(skill, level);
            let result1: Result<Flow<()>, Throwable> = attempt(|| {
                self.get_world().get_server().get_player_service().save_player_max_skill(self.get_mob().cast::<Player>().get_database_id(), skill, level);
                Flow::Next
            });
            match result1 {
                Ok(Flow::Next) => {}
                Ok(_) => unreachable!(),
                Err(thrown) => {
                    if thrown.is_a("GameDatabaseException") {
                        let e = thrown;
                    } else { throw(thrown) }
                }
            }
        } else {
            self.f().max_stats_mob.get().set(skill, level);
        }
        self.f().levels.get().set(skill, level);
    }
    pub fn get_levels(&self) -> Array<i32> {
        return self.f().levels.get();
    }
    pub fn get_experiences(&self) -> Array<i32> {
        return self.f().exps.get();
    }
    pub fn load_exp(&self, xp: &Array<PlayerExperience>) {
        {
            let mut i: i32 = 0;
            while i < xp.len() {
                self.f().exps.get().set(xp.at(i).f().skill_id.get(), xp.at(i).f().experience.get());
                i += 1;
            }
        }
    }
    pub fn load_levels(&self, lv: &Array<PlayerSkills>) {
        {
            let mut i: i32 = 0;
            while i < lv.len() {
                self.f().levels.get().set(lv.at(i).f().skill_id.get(), lv.at(i).f().skill_level.get());
                i += 1;
            }
        }
    }
    pub fn load_max_levels(&self, lv: &Array<PlayerSkills>) {
        {
            let mut i: i32 = 0;
            while i < lv.len() {
                self.f().max_stats.get().set(lv.at(i).f().skill_id.get(), lv.at(i).f().skill_level.get());
                i += 1;
            }
        }
    }
    pub fn load_exp_capped(&self, xp_cap: &Array<PlayerExperienceCapped>) {
        {
            let mut i: i32 = 0;
            while i < xp_cap.len() {
                self.f().exp_caps.get().set(xp_cap.at(i).f().skill_id.get(), xp_cap.at(i).f().date_when_capped.get());
                i += 1;
            }
        }
    }
    pub fn as_levels(&self, ex: &Array<PlayerExperience>) -> Array<PlayerSkills> {
        let levs: Array<PlayerSkills> = Array::<PlayerSkills>::new(ex.len());
        {
            let mut i: i32 = 0;
            while i < ex.len() {
                levs.set(i, PlayerSkills::new());
                levs.at(i).f().skill_id.set(ex.at(i).f().skill_id.get());
                if ex.at(i).f().skill_id.get() == Skill::HITS().get().id().unwrap() && ex.at(i).f().experience.get() >= 0 && ex.at(i).f().experience.get() < 4616 {
                    levs.at(i).f().skill_level.set(10);
                } else {
                    levs.at(i).f().skill_level.set(self.get_level_for_experience(ex.at(i).f().experience.get()));
                }
                i += 1;
            }
        }
        return levs.clone();
    }
    pub fn get_world(&self) -> World {
        return self.f().world.get();
    }
    pub fn get_mob(&self) -> Mob {
        return self.f().mob.get();
    }
    pub fn get_magic_skills(&self) -> Array<Skill> {
        return arr!([Skill::MAGIC().get()]);
    }
    pub fn get_prayer_skills(&self) -> Array<Skill> {
        return arr!([Skill::PRAYER().get()]);
    }
}
