// Translated from com.openrsc.server.plugins.Batch by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Batch(BatchFields): Obj, "com.openrsc.server.plugins.Batch" [] {
        player: Player,
        current: i32,
        total_batch: i32,
        delay: i32,
        showing_bar: bool,
        completed: bool,
        location: Point,
    }
    methods {
    }
}

impl Batch {
    pub fn new(player: &Player) -> Self {
        let this = Self::create();
        this.init(player);
        this
    }
    pub fn init(&self, player: &Player) {
        self.f().showing_bar.set(false);
        self.f().player.set(player.clone());
        self.f().location.set(player.get_location());
    }
    pub fn initialize(&self, total_batch: i32) {
        self.f().current.set(0);
        self.f().delay.set(640 * 3);
        self.f().total_batch.set(total_batch);
        self.f().completed.set(false);
    }
    pub fn start(&self) {
        if self.want_batching() && self.get_total_batch() > 1 {
            ActionSender::send_progress_bar(&self.get_player(), self.get_delay(), self.get_total_batch());
            self.f().showing_bar.set(true);
        }
    }
    pub fn stop(&self) {
        if self.want_batching() && self.is_showing_bar() {
            self.get_player().get_world().get_server().get_game_event_handler().add(&BatchSingleEvent1::new(self, &self.get_player().get_world(), &null(), self.get_delay(), &s("Close Batch Bar")));
            self.f().showing_bar.set(false);
        }
        self.f().completed.set(true);
    }
    pub fn update(&self) {
        let x_diff: i32 = i32::abs(self.f().location.get().get_x() - self.get_player().get_location().get_x());
        let y_diff: i32 = i32::abs(self.f().location.get().get_y() - self.get_player().get_location().get_y());
        if self.get_player().get_npc_interaction() == NpcInteraction::NPC_OP && self.f().current.get() == 0 && x_diff <= 1 && y_diff <= 1 {
            self.f().location.set(self.get_player().get_location());
        }
        if !self.get_player().get_location().obj().equals(&self.f().location.get().obj()) {
            self.stop();
            return;
        }
        self.increment_batch();
        if self.want_batching() && self.is_showing_bar() {
            ActionSender::send_update_progress_bar(&self.get_player(), self.get_current_batch_progress());
        }
        if self.get_current_batch_progress() == self.get_total_batch() {
            self.stop();
        }
    }
    pub fn get_player(&self) -> Player {
        return self.f().player.get();
    }
    pub fn get_delay(&self) -> i32 {
        return self.f().delay.get();
    }
    pub fn get_total_batch(&self) -> i32 {
        return self.f().total_batch.get();
    }
    pub fn increment_batch(&self) {
        self.f().current.add(1);
    }
    pub fn get_current_batch_progress(&self) -> i32 {
        return self.f().current.get();
    }
    pub fn want_batching(&self) -> bool {
        return false;
    }
    pub fn is_showing_bar(&self) -> bool {
        return self.f().showing_bar.get();
    }
    pub fn is_complete(&self) -> bool {
        return self.f().completed.get();
    }
    pub fn set_location(&self, location: &Point) {
        self.f().location.set(location.clone());
    }
}

class! {
    pub BatchSingleEvent1(BatchSingleEvent1Fields): SingleEvent, "com.openrsc.server.plugins.Batch$1" [] {
        outer: Batch,
    }
    methods {
        SINGLE_EVENT_ACTION: fn(&Obj) = |this| BatchSingleEvent1::of(this).action();
    }
}

impl BatchSingleEvent1 {
    pub fn new(outer: &Batch, world: &World, owner: &Player, delay: i32, descriptor: &Str) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.init(world, owner, delay, descriptor);
        this
    }
    pub fn init(&self, world: &World, owner: &Player, delay: i32, descriptor: &Str) {
        SingleEvent::init(self, world, owner, delay, descriptor);
    }
    pub fn action(&self) {
        ActionSender::send_remove_progress_bar(&self.f().outer.get().get_player());
    }
}
