// Translated from com.openrsc.server.model.action.WalkToMobAction by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub WalkToMobAction(WalkToMobActionFields): WalkToAction, "com.openrsc.server.model.action.WalkToMobAction" [] {
        mob: Mob,
        radius: i32,
        ignore_projectile_allowed: bool,
        action_type: ActionType,
    }
    methods {
        WALK_TO_ACTION_SHOULD_EXECUTE_INTERNAL: fn(&Obj) -> bool = |this| WalkToMobAction::of(this).should_execute_internal();
        WALK_TO_ACTION_IS_PV_P_ATTACK: fn(&Obj) -> bool = |this| WalkToMobAction::of(this).is_pv_p_attack();
    }
}

impl WalkToMobAction {
    pub fn init(&self, owner: &Player, mob: &Mob, radius: i32) {
        self.init_5(owner, mob, radius, true, ActionType::OTHER);
    }
    pub fn init_5(&self, owner: &Player, mob: &Mob, radius: i32, ignore_projectile_allowed: bool, action_type: ActionType) {
        WalkToAction::init(self, owner, &mob.get_location());
        self.f().mob.set(mob.clone());
        self.f().radius.set(radius);
        self.f().ignore_projectile_allowed.set(ignore_projectile_allowed);
        self.f().action_type.set(action_type);
    }
    pub fn get_mob(&self) -> Mob {
        return self.f().mob.get();
    }
    pub fn should_execute_internal(&self) -> bool {
        let checked_point: Point = if self.f().ignore_projectile_allowed.get() { self.get_player().get_walking_queue().get_next_movement() } else { self.get_player().get_location() };
        let pathing_check_passed: bool = PathValidation::check_adjacent_distance_5(&self.get_player().get_world(), &checked_point, &self.f().mob.get().get_location(), self.f().ignore_projectile_allowed.get(), !self.f().ignore_projectile_allowed.get());
        let action_executed_this_tick: bool = checked_point.within_range(&self.f().mob.get().get_location(), self.f().radius.get()) && pathing_check_passed;
        if self.f().action_type.get() == ActionType::ATTACKMAGIC && self.get_player().in_combat() && !action_executed_this_tick {
            self.get_player().set_walk_to_action(&null());
        }
        return action_executed_this_tick;
    }
    pub fn is_pv_p_attack(&self) -> bool {
        return self.f().mob.get().is_player() && (self.f().action_type.get() == ActionType::ATTACK || self.f().action_type.get() == ActionType::ATTACKMAGIC);
    }
}
