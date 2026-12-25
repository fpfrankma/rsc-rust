// Translated from com.openrsc.server.model.entity.UnregisterRequest by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub UnregisterRequest(UnregisterRequestFields): Obj, "com.openrsc.server.model.entity.UnregisterRequest" [] {
        force: UnregisterForcefulness,
        reason: Str,
        player: Player,
    }
    methods {
    }
}

impl UnregisterRequest {
    pub fn new(player: &Player, force: UnregisterForcefulness, reason: &Str) -> Self {
        let this = Self::create();
        this.init(player, force, reason);
        this
    }
    pub fn init(&self, player: &Player, force: UnregisterForcefulness, reason: &Str) {
        self.f().force.set(force);
        self.f().reason.set(reason.clone());
        self.f().player.set(player.clone());
    }
    pub fn execute_unregister_request(&self) {
        if self.f().force.get() == UnregisterForcefulness::FORCED || self.f().player.get().can_logout() {
            self.f().player.get().update_cache_timers_for_logout();
            self.f().player.get().alert_queued_sleepword_cancelled_by_logout();
            self.f().player.get().set_unregistering(true);
        } else {
            if self.f().force.get() == UnregisterForcefulness::WAIT_UNTIL_COMBAT_ENDS {
                if !self.f().player.get().get_unregister_event().is_null() {
                    return;
                }
                let start_destroy: i64 = System::current_time_millis();
                let unregister_event: DelayedEvent = UnregisterRequestDelayedEvent1::new(self, start_destroy, &self.f().player.get().get_world(), &self.f().player.get(), 500, &s("Unregister Player")).up();
                self.f().player.get().set_unregister_event(&unregister_event);
                self.f().player.get().get_world().get_server().get_game_event_handler().add(&unregister_event);
            } else if self.f().force.get() == UnregisterForcefulness::FAIL_IN_COMBAT {
                ActionSender::send_cant_logout(&self.f().player.get());
            }
        }
    }
}

class! {
    pub UnregisterRequestDelayedEvent1(UnregisterRequestDelayedEvent1Fields): DelayedEvent, "com.openrsc.server.model.entity.UnregisterRequest$1" [] {
        outer: UnregisterRequest,
        c_start_destroy: i64,
    }
    methods {
        GAME_TICK_EVENT_RUN: fn(&Obj) = |this| UnregisterRequestDelayedEvent1::of(this).run();
    }
}

impl UnregisterRequestDelayedEvent1 {
    pub fn new(outer: &UnregisterRequest, c_start_destroy: i64, world: &World, owner: &Player, delay_ms: i64, descriptor: &Str) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.f().c_start_destroy.set(c_start_destroy);
        this.init(world, owner, delay_ms, descriptor);
        this
    }
    pub fn init(&self, world: &World, owner: &Player, delay_ms: i64, descriptor: &Str) {
        DelayedEvent::init(self, world, owner, delay_ms, descriptor);
    }
    pub fn run(&self) {
        if self.get_owner().can_logout() || !(self.get_owner().in_combat() && self.get_owner().get_duel().is_duel_active()) && System::current_time_millis() - self.f().c_start_destroy.get() > 60000 || System::current_time_millis() - self.f().c_start_destroy.get() > 600000 {
            self.get_owner().unregister(UnregisterForcefulness::FORCED, &self.f().outer.get().f().reason.get());
            GameTickEvent::f(self).running.set(false);
        }
    }
}
