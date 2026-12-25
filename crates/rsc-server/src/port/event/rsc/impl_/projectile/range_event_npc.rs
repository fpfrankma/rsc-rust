// Translated from com.openrsc.server.event.rsc.impl.projectile.RangeEventNpc by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub RangeEventNpc(RangeEventNpcFields): GameTickEvent, "com.openrsc.server.event.rsc.impl.projectile.RangeEventNpc" [] {
        victim: Mob,
    }
    methods {
        GAME_TICK_EVENT_RUN: fn(&Obj) = |this| RangeEventNpc::of(this).run();
    }
}

impl RangeEventNpc {
    pub fn run(&self) {
        let owner: Mob = self.get_owner();
        if self.f().victim.get().is_player() && !self.f().victim.get().cast::<Player>().logged_in() || self.f().victim.get().get_skills().get_level(Skill::HITS().get().id().unwrap()) <= 0 || !owner.within_range(&self.f().victim.get()) {
            owner.reset_range();
            return;
        }
        if owner.in_combat() {
            owner.reset_range();
            return;
        }
        if !self.f().victim.get().get_location().in_bounds(owner.cast::<Npc>().get_loc().f().min_x.get() - 9, owner.cast::<Npc>().get_loc().f().min_y.get() - 9, owner.cast::<Npc>().get_loc().f().max_x.get() + 9, owner.cast::<Npc>().get_loc().f().max_y.get() + 9) && owner.is_npc() {
            owner.reset_range();
            return;
        }
        if owner.get_location().in_wilderness() && self.f().victim.get().get_location().in_wilderness() && self.is_unreachable(&self.f().victim.get()) {
            owner.walk_to_entity(self.f().victim.get().get_x(), self.f().victim.get().get_y());
            if owner.next_step(owner.get_x(), owner.get_y(), &self.f().victim.get()).is_null() {
                let player_target: Player = self.f().victim.get().cast::<Player>();
                player_target.message(&s("You got away"));
                owner.reset_range();
            }
        } else if !owner.get_location().in_wilderness() && !self.f().victim.get().get_location().in_wilderness() && self.is_unreachable(&self.f().victim.get()) {
            owner.walk_to_entity(self.f().victim.get().get_x(), self.f().victim.get().get_y());
            if owner.next_step(owner.get_x(), owner.get_y(), &self.f().victim.get()).is_null() {
                let player_target: Player = self.f().victim.get().cast::<Player>();
                player_target.message(&s("You got away"));
                owner.reset_range();
            }
        } else if !owner.get_location().in_wilderness() && !self.f().victim.get().get_location().in_wilderness() && self.is_unreachable(&self.f().victim.get()) {
            let player_target: Player = self.f().victim.get().cast::<Player>();
            player_target.message(&s("You got away"));
            owner.reset_range();
        } else {
            owner.reset_path();
            if !PathValidation::check_path(&self.get_world(), &owner.get_location(), &self.f().victim.get().get_location()) {
                owner.reset_range();
                self.stop();
                return;
            }
            owner.face(&self.f().victim.get());
            self.set_delay_ticks(3);
            if self.f().victim.get().is_player() {
                let player_target: Player = self.f().victim.get().cast::<Player>();
                if player_target.get_prayers().is_prayer_activated(Prayers::PROTECT_FROM_MISSILES) {
                    player_target.message(&cat!(owner, " is trying to shoot you!"));
                    self.stop();
                    return;
                }
            }
            let damage: i32 = RangeUtils::do_ranged_damage(&self.get_player_owner(), ItemId::LONGBOW.id(), ItemId::BRONZE_ARROWS.id(), &self.f().victim.get(), false);
            if Formulae::lose_arrow(damage) {
                let arrows: GroundItem = self.get_arrows(&self.get_player_owner());
                if arrows.is_null() {
                    for p in self.get_world().get_players().each() {
                        self.get_world().register_item(&GroundItem::new_6(&p.get_world(), ItemId::BRONZE_ARROWS.id(), self.f().victim.get().get_x(), self.f().victim.get().get_y(), 1, &p));
                    }
                } else {
                    arrows.set_amount(arrows.get_amount() + 1);
                }
            }
            if self.f().victim.get().is_player() && owner.is_npc() {
                self.f().victim.get().cast::<Player>().message(&cat!(owner, " is shooting at you!"));
            }
            self.get_world().get_server().get_game_event_handler().add(&ProjectileEvent::new(&self.get_world(), &owner, &self.f().victim.get(), damage, 2));
            owner.set_kill_type(KillType::RANGED);
        }
    }
    pub fn get_arrows(&self, player: &Player) -> GroundItem {
        return self.f().victim.get().get_view_area().get_visible_ground_item(ItemId::BRONZE_ARROWS.id(), &self.f().victim.get().get_location(), player);
    }
    pub fn is_unreachable(&self, mob: &Mob) -> bool {
        let radius: i32 = 5;
        return !self.get_owner().within_range_entity_int(mob, radius);
    }
}
