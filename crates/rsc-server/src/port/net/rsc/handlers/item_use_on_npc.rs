// Translated from com.openrsc.server.net.rsc.handlers.ItemUseOnNpc by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub ItemUseOnNpc(ItemUseOnNpcFields): Obj, "com.openrsc.server.net.rsc.handlers.ItemUseOnNpc" [PayloadProcessor] {
    }
    methods {
        PAYLOAD_PROCESSOR_PROCESS_ABSTRACTSTRUCT_PLAYER: fn(&Obj, &AbstractStruct, &Player) = |this, payload, player| ItemUseOnNpc::of(this).process_abstractstruct_player(&payload.cast(), player);
    }
}

impl ItemUseOnNpc {
    pub fn process_abstractstruct_player(&self, payload: &ItemOnMobStruct, player: &Player) {
        if player.in_combat() {
            player.message(&s("You can't do that whilst you are fighting"));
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
        let npc_index: i32 = payload.f().server_index.get();
        let affected_npc: Npc = player.get_world().get_npc(npc_index);
        let slot_index: i32 = payload.f().slot_index.get();
        let item: Item = player.get_carried_items().get_inventory().get(slot_index);
        if affected_npc.is_null() || item.is_null() {
            return;
        }
        player.set_following_4(&affected_npc, 1, false, true);
        player.set_walk_to_action(&ItemUseOnNpcWalkToMobAction1::new(self, &item, &affected_npc, player, &affected_npc, 1));
    }
}

class! {
    pub ItemUseOnNpcWalkToMobAction1(ItemUseOnNpcWalkToMobAction1Fields): WalkToMobAction, "com.openrsc.server.net.rsc.handlers.ItemUseOnNpc$1" [] {
        outer: ItemUseOnNpc,
        c_item: Item,
        c_affected_npc: Npc,
    }
    methods {
        WALK_TO_ACTION_EXECUTE_INTERNAL: fn(&Obj) = |this| ItemUseOnNpcWalkToMobAction1::of(this).execute_internal();
    }
}

impl ItemUseOnNpcWalkToMobAction1 {
    pub fn new(outer: &ItemUseOnNpc, c_item: &Item, c_affected_npc: &Npc, owner: &Player, mob: &Mob, radius: i32) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.f().c_item.set(c_item.clone());
        this.f().c_affected_npc.set(c_affected_npc.clone());
        this.init(owner, mob, radius);
        this
    }
    pub fn init(&self, owner: &Player, mob: &Mob, radius: i32) {
        WalkToMobAction::init(self, owner, mob, radius);
    }
    pub fn execute_internal(&self) {
        let interaction: NpcInteraction = NpcInteraction::NPC_USE_ITEM;
        if (!self.get_player().get_carried_items().get_inventory().contains(&self.f().c_item.get()) || self.get_player().is_busy() || self.get_player().is_ranging() || self.f().c_affected_npc.get().is_busy()) && self.f().c_item.get().get_catalog_id() != ItemId::RESETCRYSTAL.id() {
            return;
        }
        self.get_player().reset_all_2(true, false);
        NpcInteraction::set_interactions(&self.f().c_affected_npc.get(), &self.get_player(), interaction);
        let bankers: Array<i32> = arr!([NpcId::BANKER.id(), NpcId::FAIRY_BANKER.id(), NpcId::BANKER_ALKHARID.id(), NpcId::GNOME_BANKER.id(), NpcId::JUNGLE_BANKER.id()]);
        let certers: Array<i32> = arr!([NpcId::GILES.id(), NpcId::MILES.id(), NpcId::NILES.id(), NpcId::JINNO.id(), NpcId::WATTO.id(), NpcId::OWEN.id(), NpcId::CHUCK.id(), NpcId::ORVEN.id(), NpcId::PADIK.id(), NpcId::SETH.id(), NpcId::FORESTER.id(), NpcId::SIDNEY_SMITH.id(), NpcId::MORTIMER.id(), NpcId::RANDOLPH.id()]);
        if self.f().c_item.get().get_noted() && !(Functions::in_array(self.f().c_affected_npc.get().get_id(), &bankers) || Functions::in_array(self.f().c_affected_npc.get().get_id(), &certers)) {
            self.get_player().message(&s("Nothing interesting happens"));
            return;
        }
        if self.f().c_item.get().get_def(&self.get_player().get_world()).is_members_only() && !self.get_player().get_config().f().member_world.get() {
            self.get_player().message(&self.get_player().f().member_message.get());
            return;
        }
        if self.get_player().get_world().get_server().get_plugin_handler().handle_plugin_4(UseNpcTrigger::CLASS, &self.get_player(), &arr!([self.get_player().obj(), self.f().c_affected_npc.get().obj(), self.f().c_item.get().obj()]), self) {
            return;
        }
    }
}
