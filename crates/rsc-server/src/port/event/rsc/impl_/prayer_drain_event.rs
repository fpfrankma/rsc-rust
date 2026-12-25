// Translated from com.openrsc.server.event.rsc.impl.PrayerDrainEvent by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub PrayerDrainEvent(PrayerDrainEventFields): GameTickEvent, "com.openrsc.server.event.rsc.impl.PrayerDrainEvent" [] {
        player: Player,
    }
    methods {
        GAME_TICK_EVENT_RUN: fn(&Obj) = |this| PrayerDrainEvent::of(this).run();
    }
}

impl PrayerDrainEvent {
    pub fn new(world: &World, player: &Player) -> Self {
        let this = Self::create();
        this.init(world, player);
        this
    }
    pub fn init(&self, world: &World, player: &Player) {
        GameTickEvent::init(self, world, player, 1, &s("Prayer Drain Event"), DuplicationStrategy::ALLOW_MULTIPLE);
        self.f().player.set(player.clone());
    }
    pub fn run(&self) {
        if self.f().player.get().is_removed() {
            self.stop();
            return;
        }
        let entity_handler: EntityHandler = self.f().player.get().get_world().get_server().get_entity_handler();
        let prayers: Prayers = self.f().player.get().get_prayers();
        let mut total_drain_rate: i32 = 0;
        for i in Prayers::THICK_SKIN..=Prayers::PROTECT_FROM_MISSILES {
            if !prayers.is_prayer_activated(i) {
                continue;
            }
            let prayer_def: PrayerDef = entity_handler.get_prayer_def(i);
            total_drain_rate += prayer_def.get_drain_rate();
        }
        if total_drain_rate == 0 {
            return;
        }
        let point_drain: i32 = f64::ceil(((total_drain_rate * 120) as f64) / (300.0 * (1.0 + ((self.f().player.get().get_prayer_points() - 1) as f64) / 32.0))) as i32;
        let prayer_state_points: i32 = self.f().player.get().get_prayer_state_points();
        if prayer_state_points > point_drain {
            let points: i32 = prayer_state_points - point_drain;
            self.f().player.get().set_prayer_state_points(points);
            let level: i32 = f64::ceil((points as f64) / 120.0) as i32;
            if level < self.f().player.get().get_skills().get_level(Skill::PRAYER().get().id().unwrap()) {
                self.f().player.get().get_skills().set_level_3(Skill::PRAYER().get().id().unwrap(), level, true);
            }
        } else {
            self.f().player.get().set_prayer_state_points(0);
            self.f().player.get().get_prayers().reset_prayers();
            self.f().player.get().message(&s("You have run out of prayer points. Return to a church to recharge"));
            self.f().player.get().get_skills().set_level_3(Skill::PRAYER().get().id().unwrap(), 0, true);
        }
    }
}
