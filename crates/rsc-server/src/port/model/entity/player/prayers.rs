// Translated from com.openrsc.server.model.entity.player.Prayers by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Prayers(PrayersFields): Obj, "com.openrsc.server.model.entity.player.Prayers" [] {
        activated_prayers: Array<bool>,
        player: Player,
    }
    methods {
    }
}

impl Prayers {
    pub const THICK_SKIN: i32 = 0;
    pub const BURST_OF_STRENGTH: i32 = 1;
    pub const CLARITY_OF_THOUGHT: i32 = 2;
    pub const ROCK_SKIN: i32 = 3;
    pub const SUPERHUMAN_STRENGTH: i32 = 4;
    pub const IMPROVED_REFLEXES: i32 = 5;
    pub const RAPID_RESTORE: i32 = 6;
    pub const RAPID_HEAL: i32 = 7;
    pub const PROTECT_ITEMS: i32 = 8;
    pub const STEEL_SKIN: i32 = 9;
    pub const ULTIMATE_STRENGTH: i32 = 10;
    pub const INCREDIBLE_REFLEXES: i32 = 11;
    pub const PARALYZE_MONSTER: i32 = 12;
    pub const PROTECT_FROM_MISSILES: i32 = 13;
    pub fn new(player: &Player) -> Self {
        let this = Self::create();
        this.init(player);
        this
    }
    pub fn init(&self, player: &Player) {
        self.f().activated_prayers.set(Array::<bool>::new(14));
        self.f().player.set(player.clone());
    }
    pub fn is_prayer_activated(&self, prayer_id: i32) -> bool {
        return self.f().activated_prayers.get().at(prayer_id);
    }
    pub fn get_active_prayers(&self) -> Array<bool> {
        return self.f().activated_prayers.get();
    }
    pub fn set_prayer(&self, prayer_id: i32, activated: bool) {
        self.set_prayer_3(prayer_id, activated, true);
    }
    pub fn set_prayer_3(&self, prayer_id: i32, activated: bool, update_player: bool) {
        self.f().activated_prayers.get().set(prayer_id, activated);
        if update_player {
            ActionSender::send_prayers(&self.f().player.get(), &self.f().activated_prayers.get());
        }
    }
    pub fn reset_prayers(&self) {
        {
            let mut i: i32 = 0;
            while i < self.f().activated_prayers.get().len() {
                if self.f().activated_prayers.get().at(i) {
                    self.f().activated_prayers.get().set(i, false);
                }
                i += 1;
            }
        }
        ActionSender::send_prayers(&self.f().player.get(), &self.f().activated_prayers.get());
    }
}
