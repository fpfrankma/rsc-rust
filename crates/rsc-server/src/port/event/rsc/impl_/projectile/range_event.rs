// Translated from com.openrsc.server.event.rsc.impl.projectile.RangeEvent by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub RangeEvent(RangeEventFields): GameTickEvent, "com.openrsc.server.event.rsc.impl.projectile.RangeEvent" [] {
        player: Player,
        config: ServerConfiguration,
        plugin_handler: PluginHandler,
        delivered_first_projectile: bool,
        target: Mob,
    }
    methods {
        EQUALS: fn(&Obj, &Object) -> bool = |this, o| RangeEvent::of(this).equals(o);
        GAME_TICK_EVENT_RUN: fn(&Obj) = |this| RangeEvent::of(this).run();
    }
}

impl RangeEvent {
    pub fn new(world: &World, owner: &Player, tick_delay: i64, target: &Mob) -> Self {
        let this = Self::create();
        this.init(world, owner, tick_delay, target);
        this
    }
    pub fn init(&self, world: &World, owner: &Player, tick_delay: i64, target: &Mob) {
        GameTickEvent::init(self, world, owner, tick_delay, &s("Range Event"), DuplicationStrategy::ONE_PER_MOB);
        self.f().player.set(owner.clone());
        self.f().target.set(target.clone());
        self.f().config.set(world.get_server().get_config());
        self.f().plugin_handler.set(world.get_server().get_plugin_handler());
    }
    pub fn equals(&self, o: &Object) -> bool {
        if o.is::<RangeEvent>() {
            let e: RangeEvent = o.cast::<RangeEvent>();
            return e.belongs_to(&self.get_owner());
        }
        return false;
    }
    pub fn get_target(&self) -> Mob {
        return self.f().target.get();
    }
    pub fn re_target(&self, mob: &Mob) {
        self.f().target.set(mob.clone());
        self.set_delay_ticks(2);
        let current_tick: i64 = self.f().player.get().get_world().get_server().get_current_tick();
        if self.f().player.get().get_attribute_2(&s("can_range_again"), &Some(0_i64)).unwrap() > current_tick + 1 {
            self.f().player.get().set_attribute(&s("can_range_again"), &Object::from(current_tick + 1));
        }
    }
    pub fn restart(&self) {
        GameTickEvent::f(self).running.set(true);
    }
    pub fn run(&self) {
        if !GameTickEvent::f(self).running.get() {
            return;
        }
        let current_tick: i64 = self.f().player.get().get_world().get_server().get_current_tick();
        if self.f().player.get().get_attribute_2(&s("can_range_again"), &Some(0_i64)).unwrap() > current_tick {
            return;
        }
        let weapon_id: i32 = self.f().player.get().get_range_equip();
        if weapon_id == -1 || self.f().player.get().in_combat() || !self.f().player.get().logged_in() || self.f().target.get().get_skills().get_level(Skill::HITS().get().id().unwrap()) <= 0 || self.f().target.get().is_player() && (!self.f().target.get().cast::<Player>().logged_in() || !self.f().player.get().check_attack(&self.f().target.get(), true)) || !self.f().player.get().within_range(&self.f().target.get()) {
            self.f().player.get().reset_range();
            return;
        }
        let radius: i32 = if RangeUtils::is_crossbow(weapon_id) || RangeUtils::is_short_bow(weapon_id) { 4 } else { 5 };
        if !self.f().player.get().within_range_entity_int(&self.f().target.get(), radius) {
            if self.get_owner().next_step(self.get_owner().get_x(), self.get_owner().get_y(), &self.f().target.get()).is_null() {
                self.reset(ProjectileFailureReason::CANT_GET_CLOSE_ENOUGH);
                return;
            }
            self.f().player.get().walk_to_entity(self.f().target.get().get_x(), self.f().target.get().get_y());
            return;
        }
        if !self.f().player.get().finished_path() {
            self.f().player.get().reset_path();
        }
        if !PathValidation::check_path(&self.f().player.get().get_world(), &self.f().player.get().get_location(), &self.f().target.get().get_location()) {
            self.reset(ProjectileFailureReason::CANT_GET_CLEAR_SHOT);
            return;
        }
        self.f().player.get().face_2(self.f().player.get().get_x() + 1, self.f().player.get().get_y() - 1);
        if self.f().target.get().is_player() {
            let player_target: Player = self.f().target.get().cast::<Player>();
            if player_target.get_prayers().is_prayer_activated(Prayers::PROTECT_FROM_MISSILES) {
                self.f().player.get().message(&s("Player has a protection from missiles prayer active!"));
                return;
            }
            if self.f().plugin_handler.get().up::<IPluginHandler>().handle_plugin_3(PlayerRangePlayerTrigger::CLASS, &self.f().player.get(), &arr!([self.get_owner().obj(), self.f().target.get().obj()])) {
                self.reset(ProjectileFailureReason::HANDLED_BY_PLUGIN);
                return;
            }
        } else {
            if self.f().plugin_handler.get().up::<IPluginHandler>().handle_plugin_3(PlayerRangeNpcTrigger::CLASS, &self.get_player_owner(), &arr!([self.get_owner().obj(), self.f().target.get().obj()])) {
                self.reset(ProjectileFailureReason::HANDLED_BY_PLUGIN);
                return;
            }
        }
        let mut ammo_id: i32 = 0;
        let is_crossbow: bool = RangeUtils::is_crossbow(weapon_id);
        ammo_id = self.take_ammo_from_inventory(weapon_id, is_crossbow);
        if ammo_id == -1 {
            ActionSender::send_sound(&self.f().player.get(), &s("outofammo"));
            self.reset(ProjectileFailureReason::OUT_OF_AMMO);
            return;
        }
        let skill_cape: bool = SkillCapes::should_activate(&self.f().player.get(), ItemId::RANGED_CAPE);
        let mut delay: i32 = 3;
        if skill_cape {
            self.f().player.get().player_server_message(MessageType::QUEST, &s("@gre@Your Ranged cape activates, letting you shoot two arrows at once!"));
            delay = 1;
        }
        let damage: i32 = RangeUtils::do_ranged_damage(&self.f().player.get(), weapon_id, ammo_id, &self.f().target.get(), skill_cape);
        if self.f().target.get().is_player() && damage > 0 {
            self.f().player.get().inc_exp(Skill::RANGED().get().id().unwrap(), Formulae::ranged_hit_experience(&self.f().target.get(), damage), true);
        }
        RangeUtils::apply_dragon_fire_breath(&self.f().player.get(), &self.f().target.get(), self.f().delivered_first_projectile.get());
        RangeUtils::handle_arrow_loss_and_drop(&self.get_world(), &self.f().player.get(), &self.f().target.get(), damage, ammo_id);
        RangeUtils::apply_poison(&self.f().player.get(), &self.f().target.get(), ammo_id);
        self.get_owner().set_kill_type(KillType::RANGED);
        self.f().delivered_first_projectile.set(true);
        self.set_delay_ticks(delay as i64);
        self.f().player.get().set_attribute(&s("can_range_again"), &Object::from(self.get_world().get_server().get_current_tick() + (delay as i64)));
        ActionSender::send_sound(&self.f().player.get(), &s("shoot"));
        self.get_world().get_server().get_game_event_handler().add(&ProjectileEvent::new(&self.get_world(), &self.f().player.get(), &self.f().target.get(), damage, 2));
    }
    pub fn take_ammo_from_inventory(&self, weapon_id: i32, is_crossbow: bool) -> i32 {
        let ammo_ids: Array<i32> = if is_crossbow { Formulae::boltIDs().get() } else { Formulae::arrowIDs().get() };
        let inventory: Inventory = self.f().player.get().get_carried_items().get_inventory();
        for ammo_id in ammo_ids.each() {
            let slot: i32 = inventory.get_last_index_by_id(ammo_id);
            if slot == -1 {
                continue;
            }
            let ammo: Item = inventory.get(slot);
            if ammo.is_null() {
                continue;
            }
            if !self.f().config.get().f().member_world.get() && ammo_id != ItemId::BRONZE_ARROWS.id() && ammo_id != ItemId::CROSSBOW_BOLTS.id() {
                self.reset(ProjectileFailureReason::NOT_ENOUGH_AMMO_ARROWS);
                return -1;
            }
            if !is_crossbow && !RangeUtils::can_fire(weapon_id, ammo_id) {
                self.reset(ProjectileFailureReason::ARROWS_TOO_POWERFUL);
                return -1;
            }
            let item: Item = Item::new_4(ammo.get_catalog_id(), 1, false, ammo.get_item_id());
            self.f().player.get().get_carried_items().remove(&item);
            return ammo_id;
        }
        return -1;
    }
    pub fn reset(&self, reason: ProjectileFailureReason) {
        if !reason.is_null() {
            let message: Str = reason.get_text();
            if !message.is_null() {
                self.f().player.get().message(&message);
            }
        }
        self.f().player.get().reset_range();
    }
}
