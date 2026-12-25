// Translated from com.openrsc.server.event.rsc.impl.projectile.ThrowingEvent by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub ThrowingEvent(ThrowingEventFields): GameTickEvent, "com.openrsc.server.event.rsc.impl.projectile.ThrowingEvent" [] {
        delivered_first_projectile: bool,
        target: Mob,
    }
    methods {
        EQUALS: fn(&Obj, &Object) -> bool = |this, o| ThrowingEvent::of(this).equals(o);
        GAME_TICK_EVENT_RUN: fn(&Obj) = |this| ThrowingEvent::of(this).run();
    }
}

impl ThrowingEvent {
    pub fn new(world: &World, owner: &Player, ticks_delay: i64, victim: &Mob) -> Self {
        let this = Self::create();
        this.init(world, owner, ticks_delay, victim);
        this
    }
    pub fn init(&self, world: &World, owner: &Player, ticks_delay: i64, victim: &Mob) {
        GameTickEvent::init(self, world, owner, ticks_delay, &s("Throwing Event"), DuplicationStrategy::ONE_PER_MOB);
        self.f().target.set(victim.clone());
    }
    pub fn equals(&self, o: &Object) -> bool {
        if o.is::<ThrowingEvent>() {
            let e: ThrowingEvent = o.cast::<ThrowingEvent>();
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
        let current_tick: i64 = self.get_player_owner().get_world().get_server().get_current_tick();
        if self.get_player_owner().get_attribute_2(&s("can_range_again"), &Some(0_i64)).unwrap() > current_tick + 1 {
            self.get_player_owner().set_attribute(&s("can_range_again"), &Object::from(current_tick + 1));
        }
    }
    pub fn restart(&self) {
        GameTickEvent::f(self).running.set(true);
    }
    pub fn get_floor_item(&self, id: i32, player: &Player) -> GroundItem {
        return self.f().target.get().get_view_area().get_visible_ground_item(id, &self.f().target.get().get_location(), player);
    }
    pub fn can_reach(&self, mob: &Mob) -> bool {
        let mut radius: i32 = 3;
        let player_owner: Player = self.get_player_owner();
        let throwing_equip: i32 = player_owner.get_throwing_equip();
        if RangeUtils::THROWING_DARTS().get().contains(&Some(throwing_equip)) {
            radius = 4;
        }
        return player_owner.within_range_entity_int(mob, radius);
    }
    pub fn run(&self) {
        let player: Player = self.get_player_owner();
        let current_tick: i64 = player.get_world().get_server().get_current_tick();
        if player.get_attribute_2(&s("can_range_again"), &Some(0_i64)).unwrap() > current_tick {
            return;
        }
        let throwing_id: i32 = player.get_throwing_equip();
        if !player.logged_in() || player.in_combat() || self.f().target.get().is_player() && !self.f().target.get().cast::<Player>().logged_in() || self.f().target.get().get_skills().get_level(Skill::HITS().get().id().unwrap()) <= 0 || !player.check_attack(&self.f().target.get(), true) || !player.within_range(&self.f().target.get()) {
            player.reset_range();
            return;
        }
        if !self.can_reach(&self.f().target.get()) {
            player.walk_to_entity(self.f().target.get().get_x(), self.f().target.get().get_y());
            if self.get_owner().next_step(self.get_owner().get_x(), self.get_owner().get_y(), &self.f().target.get()).is_null() && throwing_id != -1 {
                player.message(&s("I can't get close enough"));
                player.reset_range();
            }
            return;
        }
        player.reset_path();
        if !PathValidation::check_path(&self.get_world(), &player.get_location(), &self.f().target.get().get_location()) {
            player.message(&s("I can't get a clear shot from here"));
            player.reset_range();
            return;
        }
        player.face_2(player.get_x() + 1, player.get_y() - 1);
        if self.f().target.get().is_player() {
            let player_target: Player = self.f().target.get().cast::<Player>();
            if player_target.get_prayers().is_prayer_activated(Prayers::PROTECT_FROM_MISSILES) {
                player.message(&s("Player has a protection from missiles prayer active!"));
                return;
            }
        }
        if self.f().target.get().is_npc() {
            if self.f().target.get().get_world().get_server().get_plugin_handler().up::<IPluginHandler>().handle_plugin_3(PlayerRangeNpcTrigger::CLASS, &self.get_player_owner(), &arr!([self.get_owner().obj(), self.f().target.get().obj()])) {
                player.reset_range();
                return;
            }
        } else {
            if self.f().target.get().get_world().get_server().get_plugin_handler().up::<IPluginHandler>().handle_plugin_3(PlayerRangePlayerTrigger::CLASS, &player, &arr!([self.get_owner().obj(), self.f().target.get().obj()])) {
                player.reset_range();
                return;
            }
        }
        if throwing_id == -1 {
            ActionSender::send_sound(&player, &s("outofammo"));
            player.message(&ProjectileFailureReason::OUT_OF_AMMO.get_text());
            player.reset_range();
            return;
        }
        let mut range_type: Item = null();
        let mut slot: i32 = 0;
        {
            slot = player.get_carried_items().get_inventory().get_last_index_by_id(throwing_id);
            if slot < 0 {
                return;
            }
            range_type = player.get_carried_items().get_inventory().get(slot);
            if range_type.is_null() {
                return;
            }
            let to_remove: Item = Item::new_4(range_type.get_catalog_id(), 1, false, range_type.get_item_id());
            player.get_carried_items().remove(&to_remove);
        }
        let skill_cape: bool = SkillCapes::should_activate(&player, ItemId::RANGED_CAPE);
        let mut delay: i32 = 3;
        if skill_cape {
            player.player_server_message(MessageType::QUEST, &s("@gre@Your Ranged cape activates, letting you shoot two arrows at once!"));
            delay = 1;
        }
        let damage: i32 = RangeUtils::do_ranged_damage(&player, throwing_id, throwing_id, &self.f().target.get(), skill_cape);
        RangeUtils::apply_dragon_fire_breath(&player, &self.f().target.get(), self.f().delivered_first_projectile.get());
        if self.f().target.get().is_player() && damage > 0 {
            player.inc_exp(Skill::RANGED().get().id().unwrap(), Formulae::ranged_hit_experience(&self.f().target.get(), damage), true);
        }
        if Formulae::lose_arrow(damage) {
            let thrown_item_on_ground: GroundItem = self.get_floor_item(throwing_id, &player);
            if !DropTable::handle_ring_of_avarice(&player, &Item::new_int_int(throwing_id, 1)) {
                if thrown_item_on_ground.is_null() || !thrown_item_on_ground.get_def().is_stackable() {
                    self.get_world().register_item(&GroundItem::new_6(&player.get_world(), throwing_id, self.f().target.get().get_x(), self.f().target.get().get_y(), 1, &player));
                } else {
                    thrown_item_on_ground.set_amount(thrown_item_on_ground.get_amount() + 1);
                }
            }
        }
        ActionSender::send_sound(&player, &s("shoot"));
        if self.get_owner().get_world().get_server().get_entity_handler().get_item_def(throwing_id).get_name().to_lower_case().contains(&s("poison")) && self.f().target.get().is_player() {
            if DataConversions::random(1, 8) == 1 {
                RangeUtils::poison_target(&self.get_owner(), &self.f().target.get(), 20);
            }
        }
        self.set_delay_ticks(delay as i64);
        player.set_attribute(&s("can_range_again"), &Object::from(self.get_world().get_server().get_current_tick() + (delay as i64)));
        self.get_owner().set_kill_type(KillType::RANGED);
        self.get_world().get_server().get_game_event_handler().add(&ProjectileEvent::new(&self.get_world(), &player, &self.f().target.get(), damage, 2));
        self.f().delivered_first_projectile.set(true);
    }
}
