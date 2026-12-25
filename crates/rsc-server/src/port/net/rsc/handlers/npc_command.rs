// Translated from com.openrsc.server.net.rsc.handlers.NpcCommand by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub NpcCommand(NpcCommandFields): Obj, "com.openrsc.server.net.rsc.handlers.NpcCommand" [PayloadProcessor] {
    }
    methods {
        PAYLOAD_PROCESSOR_PROCESS_ABSTRACTSTRUCT_PLAYER: fn(&Obj, &AbstractStruct, &Player) = |this, payload, player| NpcCommand::of(this).process_abstractstruct_player(&payload.cast(), player);
    }
}

impl NpcCommand {
    pub fn process_abstractstruct_player(&self, payload: &TargetMobStruct, player: &Player) {
        let p_id: OpcodeIn = payload.get_opcode().cast::<OpcodeIn>();
        let server_index: i32 = payload.f().server_index.get();
        if player.is_null() {
            return;
        }
        if player.in_combat() {
            player.message(&s("You can't do that whilst you are fighting"));
            return;
        }
        if player.is_busy() {
            return;
        }
        let click: bool = p_id == OpcodeIn::NPC_COMMAND;
        player.f().click.set(if click { 0 } else { 1 });
        let affected_npc: Npc = player.get_world().get_npc(server_index);
        if affected_npc.is_null() {
            return;
        }
        let def: NPCDef = affected_npc.get_def();
        let command: Str = (if click { def.get_command1() } else { def.get_command2() }).to_lower_case();
        let is_pickpocket: bool = command.equals_ignore_case(&s("pickpocket"));
        let is_gnomeball_op: bool = command.equals_ignore_case(&s("tackle")) || command.equals_ignore_case(&s("pass to"));
        let follow_radius: i32 = if is_pickpocket && player.within_range_entity_int(&affected_npc, 1) && PathValidation::check_adjacent_distance(&player.get_world(), &player.get_location(), &affected_npc.get_location(), true) { 0 } else { 1 };
        if !is_pickpocket || !player.get_location().obj().equals(&affected_npc.get_location().obj()) {
            player.set_following_4(&affected_npc, follow_radius, true, true);
        }
        let radius: i32 = 1;
        player.set_walk_to_action(&NpcCommandWalkToMobAction1::new(self, is_gnomeball_op, &affected_npc, &command, player, &affected_npc, radius));
    }
}

class! {
    pub NpcCommandWalkToMobAction1(NpcCommandWalkToMobAction1Fields): WalkToMobAction, "com.openrsc.server.net.rsc.handlers.NpcCommand$1" [] {
        outer: NpcCommand,
        c_is_gnomeball_op: bool,
        c_affected_npc: Npc,
        c_command: Str,
    }
    methods {
        WALK_TO_ACTION_EXECUTE_INTERNAL: fn(&Obj) = |this| NpcCommandWalkToMobAction1::of(this).execute_internal();
    }
}

impl NpcCommandWalkToMobAction1 {
    pub fn new(outer: &NpcCommand, c_is_gnomeball_op: bool, c_affected_npc: &Npc, c_command: &Str, owner: &Player, mob: &Mob, radius: i32) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.f().c_is_gnomeball_op.set(c_is_gnomeball_op);
        this.f().c_affected_npc.set(c_affected_npc.clone());
        this.f().c_command.set(c_command.clone());
        this.init(owner, mob, radius);
        this
    }
    pub fn init(&self, owner: &Player, mob: &Mob, radius: i32) {
        WalkToMobAction::init(self, owner, mob, radius);
    }
    pub fn execute_internal(&self) {
        let interaction: NpcInteraction = if self.f().c_is_gnomeball_op.get() { NpcInteraction::NPC_GNOMEBALL_OP } else { NpcInteraction::NPC_OP };
        if self.get_player().is_busy() || self.get_player().is_ranging() {
            return;
        }
        self.get_player().reset_all_2(true, false);
        NpcInteraction::set_interactions(&self.f().c_affected_npc.get(), &self.get_player(), interaction);
        self.get_player().get_world().get_server().get_plugin_handler().handle_plugin_4(OpNpcTrigger::CLASS, &self.get_player(), &arr!([self.get_player().obj(), self.f().c_affected_npc.get().obj(), self.f().c_command.get().obj()]), self);
    }
}
