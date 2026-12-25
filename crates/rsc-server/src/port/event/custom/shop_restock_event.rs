// Translated from com.openrsc.server.event.custom.ShopRestockEvent by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub ShopRestockEvent(ShopRestockEventFields): DelayedEvent, "com.openrsc.server.event.custom.ShopRestockEvent" [] {
        shop: Shop,
    }
    methods {
        GAME_TICK_EVENT_RUN: fn(&Obj) = |this| ShopRestockEvent::of(this).run();
    }
}

impl ShopRestockEvent {
    pub fn new(world: &World, shop: &Shop) -> Self {
        let this = Self::create();
        this.init(world, shop);
        this
    }
    pub fn init(&self, world: &World, shop: &Shop) {
        DelayedEvent::init(self, world, &null(), shop.get_respawn_rate() as i64, &s("Shop Restock Event"));
        self.f().shop.set(shop.clone());
    }
    pub fn run(&self) {
        self.f().shop.get().restock();
    }
}
