// Translated from com.openrsc.server.external.ObjectFishingDef by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub ObjectFishingDef(ObjectFishingDefFields): Obj, "com.openrsc.server.external.ObjectFishingDef" [] {
        bait_id: i32,
        defs: Array<ObjectFishDef>,
        net_id: i32,
        cascade: i32,
    }
    methods {
    }
}

impl ObjectFishingDef {
    pub fn get_bait_id(&self) -> i32 {
        return self.f().bait_id.get();
    }
    pub fn get_fish_defs(&self) -> Array<ObjectFishDef> {
        return self.f().defs.get();
    }
    pub fn get_net_id(&self) -> i32 {
        return self.f().net_id.get();
    }
    pub fn get_req_level(&self, world: &World) -> i32 {
        let mut required_level: i32 = 99;
        for def in self.f().defs.get().each() {
            if def.get_req_level() < required_level {
                required_level = def.get_req_level();
            }
        }
        return required_level;
    }
    pub fn fishing_attempt_result(&self, level: i32) -> ObjectFishDef {
        let roll: f64 = Math::random();
        for def in self.f().defs.get().each() {
            if def.get_rate(level) > roll {
                return def.clone();
            }
        }
        return null();
    }
    pub fn calculate_fish_rates(&self) {
        let max_level_to_calc_for: i32 = 143;
        let bounds: Array<SkillSuccessRate> = Array::<SkillSuccessRate>::new(self.f().defs.get().len());
        let mut i: i32 = 0;
        for def in self.f().defs.get().each() {
            def.f().bounds.set(SkillSuccessRate::new(def.f().low_rate.get(), def.f().high_rate.get(), def.f().required_level.get()));
            bounds.set({ let was = i; i += 1; was }, def.f().bounds.get());
        }
        let rate_so_far: Array<f64> = Array::<f64>::new(max_level_to_calc_for);
        if self.f().cascade.get() == 1 {
            {
                let mut fish_def_idx: i32 = 0;
                while fish_def_idx < self.f().defs.get().len() {
                    self.f().defs.get().at(fish_def_idx).f().rate.set(Array::<f64>::new(max_level_to_calc_for));
                    for level in 0..max_level_to_calc_for {
                        if level >= self.f().defs.get().at(fish_def_idx).f().required_level.get() {
                            rate_so_far.add(level, Formulae::cascade_interp(&bounds, level, fish_def_idx));
                            self.f().defs.get().at(fish_def_idx).f().rate.get().set(level, rate_so_far.at(level));
                        }
                    }
                    fish_def_idx += 1;
                }
            }
        } else {
            for def in self.f().defs.get().each() {
                def.f().rate.set(Array::<f64>::new(max_level_to_calc_for));
                for level in 0..max_level_to_calc_for {
                    if level >= def.f().required_level.get() {
                        def.f().rate.get().set(level, Formulae::interp(def.f().low_rate.get() as f64, def.f().high_rate.get() as f64, level));
                    }
                }
            }
        }
    }
}
