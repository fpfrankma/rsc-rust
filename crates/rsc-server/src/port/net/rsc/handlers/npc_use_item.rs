// Translated from com.openrsc.server.net.rsc.handlers.NpcUseItem by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub NpcUseItem(NpcUseItemFields): Obj, "com.openrsc.server.net.rsc.handlers.NpcUseItem" [PayloadProcessor] {
    }
    methods {
        PAYLOAD_PROCESSOR_PROCESS_ABSTRACTSTRUCT_PLAYER: fn(&Obj, &AbstractStruct, &Player) = |this, payload, player| NpcUseItem::of(this).process_abstractstruct_player(&payload.cast(), player);
    }
}

impl NpcUseItem {
    pub fn process_abstractstruct_player(&self, payload: &ItemOnMobStruct, player: &Player) {
        let interaction: NpcInteraction = NpcInteraction::NPC_USE_ITEM;
        if player.is_busy() {
            player.reset_path();
            return;
        }
        player.reset_all();
        let npc_index: i32 = payload.f().server_index.get();
        let affected_npc: Npc = player.get_world().get_npc(npc_index);
        let item: Item = player.get_carried_items().get_inventory().get(payload.f().slot_index.get());
        if affected_npc.is_null() || item.is_null() {
            return;
        }
        player.set_following_4(&affected_npc, 1, false, true);
        player.set_walk_to_action(&NpcUseItemWalkToMobAction1::new(self, &item, &affected_npc, interaction, player, &affected_npc, 1));
    }
}

class! {
    pub NpcUseItemWalkToMobAction1(NpcUseItemWalkToMobAction1Fields): WalkToMobAction, "com.openrsc.server.net.rsc.handlers.NpcUseItem$1" [] {
        outer: NpcUseItem,
        c_item: Item,
        c_affected_npc: Npc,
        c_interaction: NpcInteraction,
    }
    methods {
        WALK_TO_ACTION_EXECUTE_INTERNAL: fn(&Obj) = |this| NpcUseItemWalkToMobAction1::of(this).execute_internal();
    }
}

impl NpcUseItemWalkToMobAction1 {
    pub fn new(outer: &NpcUseItem, c_item: &Item, c_affected_npc: &Npc, c_interaction: NpcInteraction, owner: &Player, mob: &Mob, radius: i32) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.f().c_item.set(c_item.clone());
        this.f().c_affected_npc.set(c_affected_npc.clone());
        this.f().c_interaction.set(c_interaction);
        this.init(owner, mob, radius);
        this
    }
    pub fn init(&self, owner: &Player, mob: &Mob, radius: i32) {
        WalkToMobAction::init(self, owner, mob, radius);
    }
    pub fn execute_internal(&self) {
        if !self.get_player().get_carried_items().get_inventory().contains(&self.f().c_item.get()) || self.get_player().is_busy() || self.get_player().is_ranging() || self.f().c_affected_npc.get().is_busy() {
            return;
        }
        self.get_player().reset_all_2(true, false);
        NpcInteraction::set_interactions(&self.f().c_affected_npc.get(), &self.get_player(), self.f().c_interaction.get());
        if self.get_player().get_world().get_server().get_plugin_handler().handle_plugin_4(UseNpcTrigger::CLASS, &self.get_player(), &arr!([self.get_player().obj(), self.f().c_affected_npc.get().obj(), self.f().c_item.get().obj()]), self) {
            return;
        }
        match self.f().c_affected_npc.get().get_id() {
            _ => {
                self.get_player().message(&s("Nothing interesting happens"));
            }
        }
        if self.f().c_item.get().get_def(&self.get_player().get_world()).is_members_only() && !self.get_player().get_config().f().member_world.get() {
            self.get_player().message(&self.get_player().f().member_message.get());
            return;
        }
    }
}
