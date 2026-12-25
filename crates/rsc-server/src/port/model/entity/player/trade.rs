// Translated from com.openrsc.server.model.entity.player.Trade by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Trade(TradeFields): Obj, "com.openrsc.server.model.entity.player.Trade" [ContainerListener] {
        player: Player,
        trade_recipient: Player,
        trade_accepted: bool,
        trade_confirm_accepted: bool,
        trade_active: bool,
        trade_offer: ItemContainer,
    }
    methods {
        CONTAINER_LISTENER_FIRE_ITEM_CHANGED: fn(&Obj, i32) = |this, slot| Trade::of(this).fire_item_changed(slot);
        CONTAINER_LISTENER_FIRE_ITEMS_CHANGED: fn(&Obj) = |this| Trade::of(this).fire_items_changed();
        CONTAINER_LISTENER_FIRE_CONTAINER_FULL: fn(&Obj) = |this| Trade::of(this).fire_container_full();
    }
}

impl Trade {
    pub fn new(player: &Player) -> Self {
        let this = Self::create();
        this.init(player);
        this
    }
    pub fn init(&self, player: &Player) {
        self.f().player.set(player.clone());
        self.f().trade_offer.set(ItemContainer::new(player, 12, false));
    }
    pub fn get_trade_offer(&self) -> ItemContainer {
        return self.f().trade_offer.get();
    }
    pub fn fire_item_changed(&self, slot: i32) {
    }
    pub fn fire_items_changed(&self) {
    }
    pub fn is_trade_active(&self) -> bool {
        return self.f().trade_active.get();
    }
    pub fn set_trade_active(&self, trade_active: bool) {
        self.f().trade_active.set(trade_active);
    }
    pub fn get_trade_recipient(&self) -> Player {
        return self.f().trade_recipient.get();
    }
    pub fn set_trade_recipient(&self, trade_recipient: &Player) {
        self.f().trade_recipient.set(trade_recipient.clone());
    }
    pub fn reset_all(&self) {
        if !self.f().trade_recipient.get().is_null() && !self.f().trade_recipient.get().is_following() {
            let trade_recipient: Player = self.f().trade_recipient.get();
            self.f().trade_recipient.set(null());
            if self.f().player.get().obj().equals(&trade_recipient.get_trade().get_trade_recipient().obj()) {
                trade_recipient.get_trade().reset_all();
            }
        }
        if self.is_trade_active() {
            ActionSender::send_trade_window_close(&self.f().player.get());
        }
        self.set_trade_active(false);
        self.set_trade_accepted(false);
        self.set_trade_confirm_accepted(false);
        self.reset_offer();
    }
    pub fn reset_offer(&self) {
        self.f().trade_offer.get().clear();
    }
    pub fn is_trade_accepted(&self) -> bool {
        return self.f().trade_accepted.get();
    }
    pub fn set_trade_accepted(&self, trade_accepted: bool) {
        self.f().trade_accepted.set(trade_accepted);
    }
    pub fn is_trade_confirm_accepted(&self) -> bool {
        return self.f().trade_confirm_accepted.get();
    }
    pub fn set_trade_confirm_accepted(&self, trade_confirm_accepted: bool) {
        self.f().trade_confirm_accepted.set(trade_confirm_accepted);
    }
    pub fn add_to_offer(&self, t_item: &Item) {
        self.f().trade_offer.get().add(t_item);
    }
    pub fn fire_container_full(&self) {
    }
}
