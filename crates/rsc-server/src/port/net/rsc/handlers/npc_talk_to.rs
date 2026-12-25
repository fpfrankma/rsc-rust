// Translated from com.openrsc.server.net.rsc.handlers.NpcTalkTo by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub NpcTalkTo(NpcTalkToFields): Obj, "com.openrsc.server.net.rsc.handlers.NpcTalkTo" [PayloadProcessor] {
    }
    methods {
        PAYLOAD_PROCESSOR_PROCESS_ABSTRACTSTRUCT_PLAYER: fn(&Obj, &AbstractStruct, &Player) = |this, payload, player| NpcTalkTo::of(this).process_abstractstruct_player(&payload.cast(), player);
    }
}

impl NpcTalkTo {
    pub fn process_abstractstruct_player(&self, payload: &TargetMobStruct, player: &Player) {
        if player.in_combat() {
            player.message(&s("You can't do that whilst you are fighting"));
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
        let npc: Npc = player.get_world().get_npc(payload.f().server_index.get());
        if npc.is_null() {
            return;
        }
        player.set_following_4(&npc, 1, false, true);
        player.set_walk_to_action(&NpcTalkToWalkToMobAction1::new(self, &npc, player, player, &npc, 1));
    }
}

class! {
    pub NpcTalkToWalkToMobAction1(NpcTalkToWalkToMobAction1Fields): WalkToMobAction, "com.openrsc.server.net.rsc.handlers.NpcTalkTo$1" [] {
        outer: NpcTalkTo,
        c_npc: Npc,
        c_player: Player,
    }
    methods {
        WALK_TO_ACTION_EXECUTE_INTERNAL: fn(&Obj) = |this| NpcTalkToWalkToMobAction1::of(this).execute_internal();
    }
}

impl NpcTalkToWalkToMobAction1 {
    pub fn new(outer: &NpcTalkTo, c_npc: &Npc, c_player: &Player, owner: &Player, mob: &Mob, radius: i32) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.f().c_npc.set(c_npc.clone());
        this.f().c_player.set(c_player.clone());
        this.init(owner, mob, radius);
        this
    }
    pub fn init(&self, owner: &Player, mob: &Mob, radius: i32) {
        WalkToMobAction::init(self, owner, mob, radius);
    }
    pub fn execute_internal(&self) {
        let interaction: NpcInteraction = NpcInteraction::NPC_TALK_TO;
        if self.get_player().is_busy() || self.get_player().is_ranging() {
            return;
        }
        self.get_player().reset_all_2(true, false);
        let other_player: Player = self.f().c_npc.get().get_interacting_player();
        if self.f().c_npc.get().is_busy() || System::current_time_millis() - self.f().c_npc.get().get_combat_timer() < 640 * 5_i64 {
            if self.f().c_npc.get().is_busy() && self.f().c_npc.get().get_npc_interaction() == NpcInteraction::NPC_TALK_TO && !other_player.is_null() && !other_player.get_menu_handler().is_null() && self.f().c_npc.get().get_multi_timeout() != -1 && System::current_time_millis() - self.f().c_npc.get().get_multi_timeout() >= 20000_i64 {
                other_player.set_multi_ended_early(true);
                other_player.reset_menu_handler();
                self.f().c_npc.get().set_interacting_player(&null());
            } else {
                self.f().c_npc.get().set_player_wants_npc(true);
                self.get_player().message(&cat!(self.f().c_npc.get().get_def().get_name(), " is busy at the moment"));
                return;
            }
        }
        NpcInteraction::set_interactions(&self.f().c_npc.get(), &self.f().c_player.get(), interaction);
        self.f().c_npc.get().set_multi_timeout(-1);
        self.f().c_npc.get().set_player_wants_npc(false);
        self.get_player().get_world().get_server().get_plugin_handler().up::<IPluginHandler>().handle_plugin_3(TalkNpcTrigger::CLASS, &self.get_player(), &arr!([self.get_player().obj(), self.f().c_npc.get().obj()]));
        if !self.get_player().get_world().get_server().get_config().f().member_world.get() && self.get_player().get_world().get_server().get_entity_handler().get_npc_def(self.f().c_npc.get().get_id()).is_members() {
            self.get_player().message(&s("you must be on a members' world to do that"));
        }
    }
}
