// Translated from com.openrsc.server.external.ObjectWoodcuttingDef by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub ObjectWoodcuttingDef(ObjectWoodcuttingDefFields): Obj, "com.openrsc.server.external.ObjectWoodcuttingDef" [] {
        exp: i32,
        fell: i32,
        log_id: i32,
        required_level: i32,
        respawn_time: i32,
        low_bronze: i32,
        high_bronze: i32,
        rate_bronze: Array<f64>,
        low_iron: i32,
        high_iron: i32,
        rate_iron: Array<f64>,
        low_steel: i32,
        high_steel: i32,
        rate_steel: Array<f64>,
        low_black: i32,
        high_black: i32,
        rate_black: Array<f64>,
        low_mithril: i32,
        high_mithril: i32,
        rate_mithril: Array<f64>,
        low_adamantite: i32,
        high_adamantite: i32,
        rate_adamantite: Array<f64>,
        low_rune: i32,
        high_rune: i32,
        rate_rune: Array<f64>,
        low_dragon: i32,
        high_dragon: i32,
        rate_dragon: Array<f64>,
    }
    methods {
    }
}

impl ObjectWoodcuttingDef {
    pub fn get_exp(&self) -> i32 {
        return self.f().exp.get();
    }
    pub fn get_fell(&self) -> i32 {
        return self.f().fell.get();
    }
    pub fn get_log_id(&self) -> i32 {
        return self.f().log_id.get();
    }
    pub fn get_req_level(&self) -> i32 {
        return self.f().required_level.get();
    }
    pub fn get_respawn_time(&self) -> i32 {
        return self.f().respawn_time.get();
    }
    pub fn get_rate(&self, level: i32, axe: i32) -> f64 {
        match axe {
            12 => {
                return self.f().rate_iron.get().at(level);
            }
            88 => {
                return self.f().rate_steel.get().at(level);
            }
            428 => {
                return self.f().rate_black.get().at(level);
            }
            203 => {
                return self.f().rate_mithril.get().at(level);
            }
            204 => {
                return self.f().rate_adamantite.get().at(level);
            }
            405 => {
                return self.f().rate_rune.get().at(level);
            }
            1480 => {
                return self.f().rate_dragon.get().at(level);
            }
            _ => {
                return self.f().rate_bronze.get().at(level);
            }
        }
        unreachable!()
    }
    pub fn calculate_wood_rates(&self) {
        let max_level_to_calc_for: i32 = 143;
        self.f().rate_bronze.set(Array::<f64>::new(max_level_to_calc_for));
        for level in 0..max_level_to_calc_for {
            if level >= self.f().required_level.get() {
                self.f().rate_bronze.get().set(level, Formulae::interp(self.f().low_bronze.get() as f64, self.f().high_bronze.get() as f64, level));
            }
        }
        self.f().rate_iron.set(Array::<f64>::new(max_level_to_calc_for));
        for level in 0..max_level_to_calc_for {
            if level >= self.f().required_level.get() {
                self.f().rate_iron.get().set(level, Formulae::interp(self.f().low_iron.get() as f64, self.f().high_iron.get() as f64, level));
            }
        }
        self.f().rate_steel.set(Array::<f64>::new(max_level_to_calc_for));
        for level in 0..max_level_to_calc_for {
            if level >= self.f().required_level.get() {
                self.f().rate_steel.get().set(level, Formulae::interp(self.f().low_steel.get() as f64, self.f().high_steel.get() as f64, level));
            }
        }
        self.f().rate_black.set(Array::<f64>::new(max_level_to_calc_for));
        for level in 0..max_level_to_calc_for {
            if level >= self.f().required_level.get() {
                self.f().rate_black.get().set(level, Formulae::interp(self.f().low_black.get() as f64, self.f().high_black.get() as f64, level));
            }
        }
        self.f().rate_mithril.set(Array::<f64>::new(max_level_to_calc_for));
        for level in 0..max_level_to_calc_for {
            if level >= self.f().required_level.get() {
                self.f().rate_mithril.get().set(level, Formulae::interp(self.f().low_mithril.get() as f64, self.f().high_mithril.get() as f64, level));
            }
        }
        self.f().rate_adamantite.set(Array::<f64>::new(max_level_to_calc_for));
        for level in 0..max_level_to_calc_for {
            if level >= self.f().required_level.get() {
                self.f().rate_adamantite.get().set(level, Formulae::interp(self.f().low_adamantite.get() as f64, self.f().high_adamantite.get() as f64, level));
            }
        }
        self.f().rate_rune.set(Array::<f64>::new(max_level_to_calc_for));
        for level in 0..max_level_to_calc_for {
            if level >= self.f().required_level.get() {
                self.f().rate_rune.get().set(level, Formulae::interp(self.f().low_rune.get() as f64, self.f().high_rune.get() as f64, level));
            }
        }
        self.f().rate_dragon.set(Array::<f64>::new(max_level_to_calc_for));
        for level in 0..max_level_to_calc_for {
            if level >= self.f().required_level.get() {
                self.f().rate_dragon.get().set(level, Formulae::interp(self.f().low_dragon.get() as f64, self.f().high_dragon.get() as f64, level));
            }
        }
    }
}
