// Translated from com.openrsc.server.model.entity.player.Duel by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Duel(DuelFields): Obj, "com.openrsc.server.model.entity.player.Duel" [ContainerListener] {
        player: Player,
        duel_recipient: Player,
        duel_options: Array<bool>,
        duel_accepted: bool,
        duel_confirm_accepted: bool,
        duel_active: bool,
        duel_offer: ItemContainer,
    }
    methods {
        CONTAINER_LISTENER_FIRE_ITEM_CHANGED: fn(&Obj, i32) = |this, slot| Duel::of(this).fire_item_changed(slot);
        CONTAINER_LISTENER_FIRE_ITEMS_CHANGED: fn(&Obj) = |this| Duel::of(this).fire_items_changed();
        CONTAINER_LISTENER_FIRE_CONTAINER_FULL: fn(&Obj) = |this| Duel::of(this).fire_container_full();
    }
}

impl Duel {
    pub fn new(player: &Player) -> Self {
        let this = Self::create();
        this.init(player);
        this
    }
    pub fn init(&self, player: &Player) {
        self.f().duel_options.set(Array::<bool>::new(4));
        self.f().player.set(player.clone());
        self.f().duel_offer.set(ItemContainer::new(player, 12, false));
    }
    pub fn get_duel_recipient(&self) -> Player {
        return self.f().duel_recipient.get();
    }
    pub fn set_duel_recipient(&self, duel_recipient: &Player) {
        self.f().duel_recipient.set(duel_recipient.clone());
    }
    pub fn is_duel_accepted(&self) -> bool {
        return self.f().duel_accepted.get();
    }
    pub fn set_duel_accepted(&self, duel_accepted: bool) {
        self.f().duel_accepted.set(duel_accepted);
    }
    pub fn is_duel_confirm_accepted(&self) -> bool {
        return self.f().duel_confirm_accepted.get();
    }
    pub fn set_duel_confirm_accepted(&self, duel_confirm_accepted: bool) {
        self.f().duel_confirm_accepted.set(duel_confirm_accepted);
    }
    pub fn is_duel_active(&self) -> bool {
        return self.f().duel_active.get();
    }
    pub fn set_duel_active(&self, duel_active: bool) {
        self.f().duel_active.set(duel_active);
    }
    pub fn get_duel_offer(&self) -> ItemContainer {
        return self.f().duel_offer.get();
    }
    pub fn fire_item_changed(&self, slot: i32) {
    }
    pub fn clear_duel_options(&self) {
        for i in 0..4 {
            self.f().duel_options.get().set(i, false);
        }
    }
    pub fn get_duel_setting(&self, i: i32) -> bool {
        return self.f().duel_options.get().at(i);
    }
    pub fn set_duel_setting(&self, i: i32, b: bool) {
        self.f().duel_options.get().set(i, b);
    }
    pub fn fire_items_changed(&self) {
    }
    pub fn fire_container_full(&self) {
    }
    pub fn reset_all(&self) {
        if !self.f().duel_recipient.get().is_null() {
            let duel_recipient: Player = self.f().duel_recipient.get();
            self.f().duel_recipient.set(null());
            if self.f().player.get().obj().equals(&duel_recipient.get_duel().get_duel_recipient().obj()) {
                duel_recipient.get_duel().reset_all();
            }
        }
        if self.is_duel_active() {
            ActionSender::send_duel_window_close(&self.f().player.get());
        }
        self.set_duel_active(false);
        self.set_duel_accepted(false);
        self.set_duel_confirm_accepted(false);
        self.reset_duel_offer();
        self.clear_duel_options();
    }
    pub fn reset_duel_offer(&self) {
        self.f().duel_offer.get().clear();
    }
    pub fn add_to_duel_offer(&self, t_item: &Item) {
        self.f().duel_offer.get().add(t_item);
    }
    pub fn check_duel_items(&self) -> bool {
        for i in self.get_duel_offer().get_items().each() {
            let affected_item: Item = self.f().player.get().get_carried_items().get_inventory().get(self.f().player.get().get_carried_items().get_inventory().get_last_index_by_id_2(i.get_catalog_id(), &Optional::of(&Some(i.get_noted()))));
            if affected_item.is_null() || affected_item.get_amount() < i.get_amount() {
                return false;
            }
        }
        return true;
    }
    pub fn drop_on_death(&self) {
        let log: DeathLog = DeathLog::new(&self.f().player.get(), &self.f().duel_recipient.get(), true);
        let duel_opponent: Player = self.get_duel_recipient();
        {
            for item in self.get_duel_offer().get_items().each() {
                let affected_item: Item = self.f().player.get().get_carried_items().get_inventory().get(self.f().player.get().get_carried_items().get_inventory().get_last_index_by_id_2(item.get_catalog_id(), &Optional::of(&Some(item.get_noted()))));
                if affected_item.is_null() || item.get_amount() > affected_item.get_amount() {
                } else {
                    if self.f().player.get().get_carried_items().remove(&Item::new_4(item.get_catalog_id(), item.get_amount(), item.get_noted(), affected_item.get_item_id())) != -1 {
                        log.add_dropped_item(&item);
                        self.f().player.get().get_world().register_item(&GroundItem::new_world_int_int_int_int_player_boolean(&duel_opponent.get_world(), item.get_catalog_id(), self.f().player.get().get_x(), self.f().player.get().get_y(), item.get_amount(), &duel_opponent, item.get_noted()));
                    }
                }
            }
        }
        log.build();
        if !self.f().player.get().is_null() && !duel_opponent.is_null() {
            self.f().player.get().save();
            duel_opponent.save();
        }
    }
    pub fn is_dueling(&self) -> bool {
        return self.f().duel_active.get() && self.f().duel_confirm_accepted.get() && !self.f().duel_recipient.get().is_null() && self.f().duel_recipient.get().get_duel().is_duel_confirm_accepted();
    }
}
