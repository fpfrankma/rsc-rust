// Translated from com.openrsc.server.model.entity.update.Bubble by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Bubble(BubbleFields): Obj, "com.openrsc.server.model.entity.update.Bubble" [] {
        item_id: i32,
        owner: Player,
    }
    methods {
    }
}

impl Bubble {
    pub fn new(owner: &Player, item_id: i32) -> Self {
        let this = Self::create();
        this.init(owner, item_id);
        this
    }
    pub fn init(&self, owner: &Player, item_id: i32) {
        self.f().owner.set(owner.clone());
        self.f().item_id.set(item_id);
    }
    pub fn get_id(&self) -> i32 {
        return self.f().item_id.get();
    }
    pub fn get_owner(&self) -> Player {
        return self.f().owner.get();
    }
}
