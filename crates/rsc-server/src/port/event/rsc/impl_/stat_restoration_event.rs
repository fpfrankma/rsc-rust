// Translated from com.openrsc.server.event.rsc.impl.StatRestorationEvent by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub StatRestorationEvent(StatRestorationEventFields): GameTickEvent, "com.openrsc.server.event.rsc.impl.StatRestorationEvent" [] {
        restoring_stats: Map<Option<i32>, Option<i32>>,
        restoring_hits: Shared<Option<bool>>,
        last_stat_restoration: i64,
        last_hit_restoration: i64,
        number_skills: i64,
    }
    methods {
        GAME_TICK_EVENT_RUN: fn(&Obj) = |this| StatRestorationEvent::of(this).run();
    }
}

impl StatRestorationEvent {
    pub fn new(world: &World, mob: &Mob) -> Self {
        let this = Self::create();
        this.init(world, mob);
        this
    }
    pub fn init(&self, world: &World, mob: &Mob) {
        GameTickEvent::init(self, world, mob, 1, &s("Stat Restoration Event"), DuplicationStrategy::ALLOW_MULTIPLE);
        self.f().restoring_stats.set(Map::<Option<i32>, Option<i32>>::new());
        self.f().restoring_hits.set(Shared::<Option<bool>>::new_object(&Some(false)));
        self.f().last_stat_restoration.set(System::current_time_millis());
        self.f().last_hit_restoration.set(System::current_time_millis());
        self.f().number_skills.set((if mob.is_player() { world.get_server().get_constants().get_skills().get_skills_count() } else { 4 }) as i64);
    }
    pub fn run(&self) {
        let is_player_absent: bool = self.get_owner().is_player() && (self.get_player_owner().is_null() || self.get_player_owner().is_removed());
        let is_npc_absent: bool = self.get_owner().is_npc() && (self.get_npc_owner().is_null() || self.get_npc_owner().is_removed() && self.get_npc_owner().is_unregistering());
        if self.get_owner().is_null() || is_player_absent || is_npc_absent {
            self.stop();
            return;
        }
        let mut restored_stats: bool = false;
        let mut restored_hits: bool = false;
        let mut delta_cycles: i64 = 0;
        {
            let mut skill_index: i32 = 0;
            while (skill_index as i64) < self.f().number_skills.get() {
                'step1: {
                    if skill_index == Skill::PRAYER().get().id().unwrap() {
                        break 'step1;
                    }
                    self.check_and_start_restoration(skill_index);
                }
                skill_index += 1;
            }
        }
        let send_update: bool = !self.get_owner().is_player() || self.get_owner().cast::<Player>().get_client_limitations().f().supports_skill_update.get();
        if self.f().restoring_hits.get().get().unwrap() {
            let mut delay: i64 = (100 * 640) as i64;
            if self.get_owner().is_player() {
                let player: Player = self.get_owner().cast::<Player>();
                if player.get_prayers().is_prayer_activated(Prayers::RAPID_HEAL) {
                    delay = (50 * 640) as i64;
                }
            }
            delta_cycles = (System::current_time_millis() - self.f().last_hit_restoration.get()) / delay;
            if System::current_time_millis() - self.f().last_hit_restoration.get() > delay && self.get_owner().is_player() {
                self.normalize_level(Skill::HITS().get().id().unwrap(), send_update);
                restored_hits = true;
            } else if !self.get_owner().is_player() && (System::current_time_millis() - (self.f().last_hit_restoration.get() + delta_cycles * delay)) / (delay / 100) == 1 {
                self.normalize_level(Skill::HITS().get().id().unwrap(), true);
            }
        }
        let it: Iter<Entry<Option<i32>, Option<i32>>> = self.f().restoring_stats.get().entry_set().iterator();
        while it.has_next() {
            let set: Entry<Option<i32>, Option<i32>> = it.next();
            let stat: i32 = set.get_key().unwrap();
            let mut delay: i64 = (100 * 640) as i64;
            if self.get_owner().is_player() {
                let player: Player = self.get_owner().cast::<Player>();
                if player.get_prayers().is_prayer_activated(Prayers::RAPID_RESTORE) {
                    delay = (50 * 640) as i64;
                }
            }
            if System::current_time_millis() - self.f().last_stat_restoration.get() > delay {
                self.normalize_level(stat, send_update);
                restored_stats = true;
                if self.f().restoring_stats.get().get(&Some(stat)).unwrap() == 0 {
                    it.remove_last();
                    if self.get_owner().is_player() {
                        let player: Player = self.get_owner().cast::<Player>();
                        player.message(&cat!("Your ", self.get_owner().get_world().get_server().get_constants().get_skills().get_skill_name(stat).to_lower_case(), " ability has returned to normal."));
                    }
                }
            }
        }
        if restored_hits {
            self.f().last_hit_restoration.set(System::current_time_millis());
        }
        if restored_stats {
            self.f().last_stat_restoration.set(System::current_time_millis());
        }
        if !send_update && (restored_hits || restored_stats) {
            self.get_owner().get_skills().send_update_all();
        }
    }
    pub fn normalize_level(&self, skill: i32, send_update: bool) {
        let mut cur: i32 = self.get_owner().get_skills().get_level(skill);
        let norm: i32 = self.get_owner().get_skills().get_max_stat(skill);
        let mut diff: i32 = 0;
        if cur > norm {
            self.get_owner().get_skills().set_level_4(skill, cur - 1, send_update, true);
            diff = -1;
        } else if cur < norm {
            self.get_owner().get_skills().set_level_4(skill, cur + 1, send_update, true);
            diff = 1;
        }
        cur += diff;
        if cur == norm {
            if skill == Skill::HITS().get().id().unwrap() {
                self.f().restoring_hits.get().set(&Some(false));
            } else {
                self.f().restoring_stats.get().put(&Some(skill), &Some(0));
            }
        }
    }
    pub fn needs_restore(&self, id: i32) -> bool {
        let cur_stat: i32 = self.get_owner().get_skills().get_level(id);
        let max_stat: i32 = self.get_owner().get_skills().get_max_stat(id);
        return cur_stat > max_stat || cur_stat < max_stat;
    }
    pub fn check_and_start_restoration(&self, id: i32) {
        let to_restore: bool = self.needs_restore(id);
        if id == Skill::HITS().get().id().unwrap() {
            if self.f().restoring_hits.get().get().unwrap() {
                return;
            }
            if to_restore {
                self.f().restoring_hits.get().set(&Some(true));
            }
        } else {
            if self.f().restoring_stats.get().contains_key(&Some(id)) {
                return;
            }
            if to_restore {
                self.f().restoring_stats.get().put(&Some(id), &Some(1));
            }
        }
    }
    pub fn try_resync_stat(&self) {
        if self.f().restoring_stats.get().size() == 0 {
            self.f().last_stat_restoration.set(System::current_time_millis());
        }
    }
    pub fn try_resync_hit(&self) {
        let to_restore: bool = self.needs_restore(Skill::HITS().get().id().unwrap());
        if !to_restore {
            self.f().last_hit_restoration.set(System::current_time_millis());
            self.f().restoring_hits.get().set(&Some(false));
        }
    }
}
