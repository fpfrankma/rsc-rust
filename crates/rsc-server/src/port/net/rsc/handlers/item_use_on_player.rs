// Translated from com.openrsc.server.net.rsc.handlers.ItemUseOnPlayer by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub ItemUseOnPlayer(ItemUseOnPlayerFields): Obj, "com.openrsc.server.net.rsc.handlers.ItemUseOnPlayer" [PayloadProcessor] {
    }
    methods {
        PAYLOAD_PROCESSOR_PROCESS_ABSTRACTSTRUCT_PLAYER: fn(&Obj, &AbstractStruct, &Player) = |this, payload, player| ItemUseOnPlayer::of(this).process_abstractstruct_player(&payload.cast(), player);
    }
}

impl ItemUseOnPlayer {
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
        let affected_player: Player = player.get_world().get_player(payload.f().server_index.get());
        let item: Item = player.get_carried_items().get_inventory().get(payload.f().slot_index.get());
        if affected_player.is_null() || item.is_null() || item.get_item_status().get_noted() {
            player.message(&s("Nothing interesting happens"));
            return;
        }
        if !affected_player.can_be_reattacked() {
            player.reset_path();
            return;
        }
        let mut radius: i32 = 1;
        if item.get_catalog_id() == ItemId::GNOME_BALL.id() {
            radius = 10;
        }
        player.set_following(&affected_player);
        player.set_walk_to_action(&ItemUseOnPlayerWalkToMobAction1::new(self, &item, &affected_player, player, &affected_player, radius));
    }
}

class! {
    pub ItemUseOnPlayerWalkToMobAction1(ItemUseOnPlayerWalkToMobAction1Fields): WalkToMobAction, "com.openrsc.server.net.rsc.handlers.ItemUseOnPlayer$1" [] {
        outer: ItemUseOnPlayer,
        c_item: Item,
        c_affected_player: Player,
    }
    methods {
        WALK_TO_ACTION_EXECUTE_INTERNAL: fn(&Obj) = |this| ItemUseOnPlayerWalkToMobAction1::of(this).execute_internal();
    }
}

impl ItemUseOnPlayerWalkToMobAction1 {
    pub fn new(outer: &ItemUseOnPlayer, c_item: &Item, c_affected_player: &Player, owner: &Player, mob: &Mob, radius: i32) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.f().c_item.set(c_item.clone());
        this.f().c_affected_player.set(c_affected_player.clone());
        this.init(owner, mob, radius);
        this
    }
    pub fn init(&self, owner: &Player, mob: &Mob, radius: i32) {
        WalkToMobAction::init(self, owner, mob, radius);
    }
    pub fn execute_internal(&self) {
        self.get_player().reset_path();
        self.get_player().reset_following();
        if !self.get_player().get_carried_items().get_inventory().contains(&self.f().c_item.get()) || !self.get_player().can_reach(&self.f().c_affected_player.get()) || self.get_player().is_busy() || self.get_player().is_ranging() {
            return;
        }
        self.get_player().reset_all();
        self.get_player().face(&self.f().c_affected_player.get());
        if self.f().c_item.get().get_def(&self.get_player().get_world()).is_members_only() && !self.get_player().get_config().f().member_world.get() {
            self.get_player().message(&self.get_player().f().member_message.get());
            return;
        }
        self.get_player().get_world().get_server().get_plugin_handler().handle_plugin_4(UsePlayerTrigger::CLASS, &self.get_player(), &arr!([self.get_player().obj(), self.f().c_affected_player.get().obj(), self.f().c_item.get().obj()]), self);
    }
}
