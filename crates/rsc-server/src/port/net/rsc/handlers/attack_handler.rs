// Translated from com.openrsc.server.net.rsc.handlers.AttackHandler by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub AttackHandler(AttackHandlerFields): Obj, "com.openrsc.server.net.rsc.handlers.AttackHandler" [PayloadProcessor] {
    }
    methods {
        PAYLOAD_PROCESSOR_PROCESS_ABSTRACTSTRUCT_PLAYER: fn(&Obj, &AbstractStruct, &Player) = |this, payload, player| AttackHandler::of(this).process_abstractstruct_player(&payload.cast(), player);
    }
}

impl AttackHandler {
    pub fn process_abstractstruct_player(&self, payload: &TargetMobStruct, player: &Player) {
        let p_id: OpcodeIn = payload.get_opcode().cast::<OpcodeIn>();
        if player.in_combat() {
            player.message(&s("You are already busy fighting!"));
            player.reset_path();
            return;
        }
        if player.get_duel().is_dueling() {
            return;
        }
        if player.is_busy() {
            player.reset_path();
            return;
        }
        player.reset_all();
        let mut affected_mob: Mob = null();
        if p_id == OpcodeIn::PLAYER_ATTACK {
            affected_mob = player.get_world().get_player(payload.f().server_index.get()).up();
        } else if p_id == OpcodeIn::NPC_ATTACK {
            affected_mob = player.get_world().get_npc(payload.f().server_index.get()).up();
        }
        if affected_mob.is_null() || affected_mob.obj().equals(&player.obj()) {
            player.reset_path();
            return;
        }
        if affected_mob.is_player() {
            let pl: Player = affected_mob.cast::<Player>();
            if !pl.can_be_reattacked() {
                if pl.get_location().in_wilderness() {
                    player.reset_path();
                }
                return;
            }
        } else {
            let n: Npc = affected_mob.cast::<Npc>();
            let cur_tick: i64 = player.get_world().get_server().get_current_tick();
            let run_tick: i64 = n.get_ran_away_timer();
            if n.is_respawning() {
                return;
            }
            if n.get_x() == 0 && n.get_y() == 0 {
                return;
            }
            if n.get_id() == NpcId::OGRE_TRAINING_CAMP.id() {
                let melee: bool = player.get_range_equip() < 0 && player.get_throwing_equip() < 0;
                let in_pen: bool = player.get_x() >= 663 && player.get_x() <= 668 && player.get_y() >= 531 && player.get_y() <= 535;
                if melee || in_pen {
                    player.message(&s("these ogres are for range combat training only"));
                    return;
                }
            } else if Functions::in_array_object_objects(&n.get_id().obj(), &arr!([NpcId::BATTLE_MAGE_GUTHIX.id().obj(), NpcId::BATTLE_MAGE_ZAMORAK.id().obj(), NpcId::BATTLE_MAGE_SARADOMIN.id().obj()])) && (!player.get_cache().has_key(&s("mage_arena")) || player.get_cache().get_int(&s("mage_arena")) < 2) {
                player.message(&s("you are not yet ready to fight the battle mages"));
                return;
            } else if cur_tick <= run_tick || cur_tick <= run_tick + 1 && !n.finished_path() {
                player.reset_path();
                return;
            }
        }
        if player.get_range_equip() < 0 && player.get_throwing_equip() < 0 {
            if affected_mob.is_player() && !player.finished_path() && !affected_mob.finished_path() {
                let mut pidless_catching_distance_offset: i32 = 0;
                if !player.will_be_processed_before(&affected_mob.cast::<Player>()) {
                    pidless_catching_distance_offset += 1;
                }
                if player.get_location().get_distance_pythagoras(&affected_mob.get_location()) > 3 + pidless_catching_distance_offset {
                    player.reset_path();
                    return;
                }
            }
            player.set_following_4(&affected_mob, 0, false, true);
            let radius: i32 = if affected_mob.is_player() { 1 } else { 1 };
            player.set_walk_to_action(&AttackHandlerWalkToMobAction1::new(self, player, &affected_mob, radius, true, ActionType::ATTACK));
        } else {
            if !player.check_attack(&affected_mob, true) {
                return;
            }
            let target: Mob = affected_mob.clone();
            player.reset_path();
            let radius: i32 = player.get_projectile_radius();
            player.set_following_3(&affected_mob, radius, false);
            player.set_walk_to_action(&AttackHandlerWalkToMobAction2::new(self, &target, player, &affected_mob, radius, false, ActionType::ATTACK));
        }
    }
}

class! {
    pub AttackHandlerWalkToMobAction1(AttackHandlerWalkToMobAction1Fields): WalkToMobAction, "com.openrsc.server.net.rsc.handlers.AttackHandler$1" [] {
        outer: AttackHandler,
    }
    methods {
        WALK_TO_ACTION_EXECUTE_INTERNAL: fn(&Obj) = |this| AttackHandlerWalkToMobAction1::of(this).execute_internal();
    }
}

impl AttackHandlerWalkToMobAction1 {
    pub fn new(outer: &AttackHandler, owner: &Player, mob: &Mob, radius: i32, ignore_projectile_allowed: bool, action_type: ActionType) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.init(owner, mob, radius, ignore_projectile_allowed, action_type);
        this
    }
    pub fn init(&self, owner: &Player, mob: &Mob, radius: i32, ignore_projectile_allowed: bool, action_type: ActionType) {
        WalkToMobAction::init_5(self, owner, mob, radius, ignore_projectile_allowed, action_type);
    }
    pub fn execute_internal(&self) {
        self.get_player().reset_following();
        if WalkToMobAction::f(self).mob.get().in_combat() && self.get_player().get_range_equip() < 0 && self.get_player().get_throwing_equip() < 0 {
            self.get_player().message(&s("I can't get close enough"));
            return;
        }
        if self.get_player().is_busy() || WalkToMobAction::f(self).mob.get().is_busy() || !self.get_player().check_attack(&WalkToMobAction::f(self).mob.get(), false) {
            return;
        }
        if WalkToMobAction::f(self).mob.get().is_npc() {
            let interaction: NpcInteraction = NpcInteraction::NPC_ATTACK;
            NpcInteraction::set_interactions(&WalkToMobAction::f(self).mob.get().cast::<Npc>(), &self.get_player(), interaction);
            self.get_player().get_world().get_server().get_plugin_handler().handle_plugin_4(AttackNpcTrigger::CLASS, &self.get_player(), &arr!([self.get_player().obj(), WalkToMobAction::f(self).mob.get().cast::<Npc>().obj()]), self);
        } else {
            self.get_player().get_world().get_server().get_plugin_handler().handle_plugin_4(AttackPlayerTrigger::CLASS, &self.get_player(), &arr!([self.get_player().obj(), WalkToMobAction::f(self).mob.get().obj()]), self);
        }
    }
}

class! {
    pub AttackHandlerWalkToMobAction2(AttackHandlerWalkToMobAction2Fields): WalkToMobAction, "com.openrsc.server.net.rsc.handlers.AttackHandler$2" [] {
        outer: AttackHandler,
        c_target: Mob,
    }
    methods {
        WALK_TO_ACTION_EXECUTE_INTERNAL: fn(&Obj) = |this| AttackHandlerWalkToMobAction2::of(this).execute_internal();
    }
}

impl AttackHandlerWalkToMobAction2 {
    pub fn new(outer: &AttackHandler, c_target: &Mob, owner: &Player, mob: &Mob, radius: i32, ignore_projectile_allowed: bool, action_type: ActionType) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.f().c_target.set(c_target.clone());
        this.init(owner, mob, radius, ignore_projectile_allowed, action_type);
        this
    }
    pub fn init(&self, owner: &Player, mob: &Mob, radius: i32, ignore_projectile_allowed: bool, action_type: ActionType) {
        WalkToMobAction::init_5(self, owner, mob, radius, ignore_projectile_allowed, action_type);
    }
    pub fn execute_internal(&self) {
        if self.get_player().is_busy() || self.get_player().in_combat() {
            return;
        }
        self.get_player().reset_following();
        if self.get_mob().is_player() {
            let affected_player: Player = self.get_mob().cast::<Player>();
            self.get_player().set_skulled_on(&affected_player);
            affected_player.get_trade().reset_all();
            if !affected_player.get_menu_handler().is_null() {
                affected_player.reset_menu_handler();
            }
            if affected_player.accessing_bank() {
                affected_player.reset_bank();
            }
            if affected_player.accessing_shop() {
                affected_player.reset_shop();
            }
        }
        self.get_player().face_2(self.get_player().get_x() + 1, self.get_player().get_y() - 1);
        if self.get_player().get_range_equip() > 0 {
            let game_event_handler: GameEventHandler = self.get_player().get_world().get_server().get_game_event_handler();
            let mut range_event: RangeEvent = null();
            for game_tick_event in game_event_handler.get_player_events(&self.get_player()).each() {
                if game_tick_event.is::<RangeEvent>() {
                    range_event = game_tick_event.cast::<RangeEvent>();
                    break;
                }
            }
            if !range_event.is_null() {
                if !range_event.get_target().obj().equals(&self.get_mob().obj()) {
                    range_event.re_target(&self.get_mob());
                }
                range_event.restart();
                self.get_player().set_range_event(&range_event);
                return;
            }
            range_event = RangeEvent::new(&self.get_player().get_world(), &self.get_player(), 1, &self.f().c_target.get());
            self.get_player().set_range_event(&range_event);
            game_event_handler.add(&range_event);
        } else {
            let game_event_handler: GameEventHandler = self.get_player().get_world().get_server().get_game_event_handler();
            let mut throwing_event: ThrowingEvent = null();
            for game_tick_event in game_event_handler.get_player_events(&self.get_player()).each() {
                if game_tick_event.is::<ThrowingEvent>() {
                    throwing_event = game_tick_event.cast::<ThrowingEvent>();
                    break;
                }
            }
            if !throwing_event.is_null() {
                if !throwing_event.get_target().obj().equals(&self.get_mob().obj()) {
                    throwing_event.re_target(&self.get_mob());
                }
                throwing_event.restart();
                self.get_player().set_throwing_event(&throwing_event);
                return;
            }
            throwing_event = ThrowingEvent::new(&self.get_player().get_world(), &self.get_player(), 1, &self.f().c_target.get());
            self.get_player().set_throwing_event(&throwing_event);
            game_event_handler.add(&throwing_event);
        }
    }
}
